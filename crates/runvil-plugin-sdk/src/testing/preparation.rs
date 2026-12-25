//! Exercise ownership and wake-ups through the same ABI as third party Plugins.

use super::load_with;
use crate::{
    BoxFuture, Pack, PackInfo, Plugin, PluginHost, PluginRun, Preparation, Refusal, ToolCall,
    ToolError, ToolInfo, ToolOutput,
};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::task::Poll;

struct Installation;
struct View(bool);
struct Catalog {
    refuse: bool,
    ready: Arc<AtomicBool>,
}

static DROPPED: AtomicUsize = AtomicUsize::new(0);

impl Plugin for Installation {
    const NAME: &'static str = "example";
    const VERSION: &'static str = "1.0.0";
    const PACKS: &'static [PackInfo] = &[PackInfo::new("example/tools")];

    fn load() -> Result<Self, Refusal> {
        Err(Refusal::new("requires credentials"))
    }

    fn load_with(credentials: &str) -> Result<Self, Refusal> {
        assert_eq!(credentials, r#"{"account":"test"}"#);
        Ok(Self)
    }

    fn attach_with(&self, settings: &str) -> Result<Option<Box<dyn PluginHost>>, Refusal> {
        let refuse = match settings {
            r#"{"allow":true}"# => false,
            r#"{"allow":false}"# => true,
            _ => return Err(Refusal::new("missing selection")),
        };
        Ok(Some(Box::new(View(refuse))))
    }
}

impl PluginHost for View {
    fn begin_run(&self) -> Result<Box<dyn PluginRun>, Refusal> {
        Ok(Box::new(Self(self.0)))
    }
}

impl PluginRun for View {
    fn new_pack(&self, name: &str) -> Result<Box<dyn Pack>, Refusal> {
        assert_eq!(name, "example/tools");
        Ok(Box::new(Catalog {
            refuse: self.0,
            ready: Arc::default(),
        }))
    }
}

impl Drop for Catalog {
    fn drop(&mut self) {
        DROPPED.fetch_add(1, Ordering::SeqCst);
    }
}

impl Pack for Catalog {
    fn prepare(&self, mode: Preparation) -> Option<BoxFuture<'static, Result<Value, Refusal>>> {
        assert!(matches!(mode, Preparation::Required));
        let mut first = true;
        let refuse = self.refuse;
        let ready = self.ready.clone();
        Some(Box::pin(std::future::poll_fn(move |cx| {
            if std::mem::take(&mut first) {
                cx.waker().wake_by_ref();
                return Poll::Pending;
            }
            if refuse {
                return Poll::Ready(Err(Refusal::new("catalog unavailable")));
            }
            assert!(!ready.swap(true, Ordering::SeqCst));
            Poll::Ready(Ok(json!({"generation":1})))
        })))
    }

    fn tools(&self) -> Vec<ToolInfo> {
        assert!(self.ready.load(Ordering::SeqCst));
        vec![ToolInfo::new("find", "Find", json!({"type":"object"}))]
    }

    fn call<'a>(&'a self, _: ToolCall<'a>) -> BoxFuture<'a, Result<ToolOutput, ToolError>> {
        unreachable!()
    }
}

#[test]
fn one_installation_has_independent_views_and_deletes_each_pending_pack_once() {
    let plugin = load_with::<Installation>(r#"{"account":"test"}"#).unwrap();
    assert!(plugin.attach_host().is_err());
    let allowed = plugin.attach_with(r#"{"allow":true}"#).unwrap();
    let denied = plugin.attach_with(r#"{"allow":false}"#).unwrap();
    let run = allowed.begin_run().unwrap();
    let pack = run.new_pack("example/tools").unwrap();
    assert_eq!(pack.tools()[0].name, "find");
    assert_eq!(pack.catalog_metadata(), &json!({"generation":1}));
    assert_eq!(DROPPED.load(Ordering::SeqCst), 0);
    assert!(
        denied
            .begin_run()
            .unwrap()
            .new_pack("example/tools")
            .is_err()
    );
    assert_eq!(DROPPED.load(Ordering::SeqCst), 1);
    drop(pack);
    assert_eq!(DROPPED.load(Ordering::SeqCst), 2);
}
