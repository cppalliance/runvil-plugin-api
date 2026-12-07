---
name: A cargo deny check in the four Runvil repos that lack one
overview: Five of the nine Runvil repos that hold code check their locked dependencies with cargo deny in a CI job named supply-chain, and the other four pass CI whatever their dependencies hold. On 2026-12-07 two security advisories against serde_json failed CI in the five while the four, which locked affected versions too, passed. runvil-cloud-providers, runvil-plugin-api, runvil-plugin-bashkit, and runvil-plugin-std each gain the same job and a deny.toml copied from runvil-plugin-web, after two lockfile updates that the check requires on its first run.
todos:
  - id: plugin-api-pr
    content: "In runvil-plugin-api, on a branch cargo-deny, commit this plan alone in plan/, then deny.toml and the supply-chain job; run cargo deny 0.20.2 on the branch; with Andrew's yes, push it to his fork and open the pull request (cppalliance/runvil-plugin-api#11, opened as a draft)"
    status: completed
  - id: other-prs
    content: "On a branch cargo-deny in runvil-cloud-providers, runvil-plugin-bashkit, and runvil-plugin-std, commit the repo's lockfile update where it needs one, then deny.toml and the supply-chain job, linking to this plan through cppalliance/runvil-plugin-api#11; create the runvil-cloud-providers fork, push the branches, and open the three pull requests (cppalliance/runvil-cloud-providers#3, cppalliance/runvil-plugin-bashkit#11, cppalliance/runvil-plugin-std#14)"
    status: completed
  - id: all-tests
    content: "After the four merges, run tools/run-all-tests.mjs in runvil and give Andrew the result"
    status: pending
isProject: false
---

# Check dependencies against security advisories in four more Runvil repos

Terms used below:

- **cargo deny**: a tool that reads a Rust repo's `Cargo.lock` and a `deny.toml` configuration file, and fails when a locked crate version breaks one of the configuration's rules.
- **Advisory**: an entry in the RustSec advisory database (`github.com/rustsec/advisory-db`), the public list of Rust crate versions with known security problems. Each has an ID such as RUSTSEC-2026-0649 and names the versions that fix it.
- **Yanked**: a crate version that its publisher has withdrawn from crates.io. Existing lockfiles can still use it, and new ones cannot.
- **`supply-chain` job**: the CI job in runvil, runvil-harness, runvil-workshop, runvil-gateway, and runvil-plugin-web that runs cargo deny, and in all of them except runvil-gateway cargo audit as well.
- **Plugin repos**: runvil-plugin-api, runvil-plugin-bashkit, runvil-plugin-std, and runvil-plugin-web, which hold Runvil's Plugins, the entry points that add tools to Runvil. runvil-plugin-bashkit's Plugin wraps the `bashkit` crate, a bash shell written in Rust.
- **All tests script**: `tools/run-all-tests.mjs` in runvil. Run with a GitHub token, it starts the CI workflow of each of the nine Runvil repos that hold code on `master`, waits for the nine runs, and prints one summary that gives each run's result and test counts.

<product-contract>

## Product Requirements

runvil, runvil-harness, runvil-workshop, runvil-gateway, and runvil-plugin-web fail CI when a locked crate version has an advisory, is yanked, is under a license outside an allow list, or comes from an unlisted source. runvil-cloud-providers, runvil-plugin-api, runvil-plugin-bashkit, and runvil-plugin-std run their tests, clippy, and format checks, and pass CI whatever their dependencies hold. Each of the four gains the `supply-chain` job and a `deny.toml`, so a vulnerable dependency fails its CI as it does in the other five.

- Problem and users:
  - On 2026-12-07 two advisories against `serde_json`, RUSTSEC-2026-0649 and RUSTSEC-2026-0650 (fixed in 1.0.157), failed the `supply-chain` job in the five repos. The four locked affected versions as well, 1.0.151 in runvil-cloud-providers and 1.0.154 in runvil-plugin-api, runvil-plugin-bashkit, and runvil-plugin-std, and their CI passed. All nine repos moved to 1.0.157 that day.
  - Andrew Rogers owns the Runvil CI workflows and reads their results; reviewers of each repo read the job's log when it fails.
- Goals:
  - A locked crate version with an advisory, or a yanked one, fails CI in each of the four repos.
  - The job and `deny.toml` follow runvil-plugin-web's: the same tools, steps, and rules, apart from each repo's git sources and one extra license in runvil-plugin-bashkit. The `deny.toml` files of the other four repos stay as they are. Each lists its own git sources; runvil allows fewer licenses; runvil-workshop allows `bzip2-1.0.6` as well; runvil-workshop and runvil-gateway state one crate's license by hand; and all four forbid `serde_json`'s `preserve_order` feature.
- Non-goals:
  - Changes to the `supply-chain` job of the five repos that run it.
  - The "One rustls crypto backend" step, which four of the five run in the same job to keep the `ring` crate out of the build.
- Success criteria:
  - The `supply-chain` job passes on each of the four repos' `master`.
  - After the merges, one run of the All tests script reports all nine CI runs passed.
- Constraints:
  - cargo deny downloads the advisory database at the start of each run, so a run can fail on a day when the repo is unchanged. The five repos failed that way on 2026-12-07.
  - The team keeps topic branches in personal forks, so each change goes up as a pull request from Andrew's fork.
  - When a reviewer has approved a pull request and its CI has passed, Andrew pushes it to `master` from his machine with `git push upstream <branch>:master`, which keeps the history linear. GitHub's merge button is unused.
  - Andrew's forks `rogers-andrew/runvil-plugin-api`, `rogers-andrew/runvil-plugin-bashkit`, and `rogers-andrew/runvil-plugin-std` exist. runvil-cloud-providers needs a new fork. Creating it puts a public copy of the repo under his GitHub account, because GitHub makes a fork of a public repo public, so it waits for his yes.
- Open questions: None

## Functional Specification

Each CI run of the four repos gains a `supply-chain` job that runs beside the existing jobs. It installs cargo deny and cargo audit, a second tool that checks `Cargo.lock` against the same advisory database, and runs `cargo deny check` and then `cargo audit`. A finding at error level fails the job and so the run, and the repo's other jobs run to the end either way.

- Actors and workflows:
  - GitHub Actions runs the job wherever the repo's CI runs: on push, on pull request, on a by-hand start, and in runvil-cloud-providers on its daily schedule at 06:00 UTC (`runvil-cloud-providers/.github/workflows/ci.yml`). There the daily run fails within a day of an advisory's publication, whether or not anyone pushes.
  - When the job fails on an advisory, a maintainer moves the crate to a fixed version with `cargo update -p <crate>`. When the advisory lists every version as affected and its problem does not apply to the repo, the maintainer adds its ID to `ignore` in `deny.toml` with a comment giving the reason.
- Inputs and outputs:
  - Inputs: the repo's `Cargo.lock`, its `deny.toml`, and the advisory database as of the run.
  - Output: the job log lists each finding with the crate, its version, the advisory ID or the rule it breaks, and the chain of crates that brings it in. The job ends in success or failure.
- States and validation, as `deny.toml` sets them:
  - Advisories: a vulnerability or a yanked version fails. An advisory that a crate is unmaintained fails only for a crate the repo's own `Cargo.toml` names (`unmaintained = "workspace"`).
  - Licenses: a crate whose license is outside the allow list fails.
  - Bans: two versions of one crate, or a `*` version requirement, print a warning.
  - Sources: crates come from crates.io, and git dependencies only from the repos that `allow-git` lists.
- Errors and recovery:
  - A job stops at its first failing step, so `cargo audit` runs only when `cargo deny check` passes.
  - A warning prints in the log and leaves the job passing. The allow list holds licenses that a repo's crates leave unused, and cargo deny prints a `license-not-encountered` warning for each, as it does in the five repos.
- Security and privacy behavior:
  - The job reads public data only: the repo, crate metadata from crates.io, and the advisory database. It uses the permissions each workflow grants its jobs already.
- Acceptance criteria:
  - cargo deny 0.20.2 reports `advisories ok, bans ok, licenses ok, sources ok` on each repo with its new `deny.toml`.
  - Each pull request's CI shows the `supply-chain` job passing, `cargo audit` included.
  - With `serde_json` moved back to 1.0.154 in a scratch copy of runvil-plugin-api, `cargo deny check` fails on RUSTSEC-2026-0649 and RUSTSEC-2026-0650, so the job would have caught the advisories of 2026-12-07 (checked on 2026-12-07).

</product-contract>
<implementation-contract>

## Technical Design

Each repo gains a root `deny.toml` copied from `runvil-plugin-web/deny.toml`, and a `supply-chain` job in `.github/workflows/ci.yml` copied from the same repo, minus its step that checks the rustls crypto backend. runvil-cloud-providers and runvil-plugin-bashkit need lockfile updates first, and runvil-plugin-bashkit's license allow list gains one license.

- Architecture:
  - The new job runs on `ubuntu-latest` with the first four of the five steps of runvil-plugin-web's job (`runvil-plugin-web/.github/workflows/ci.yml`): `actions/checkout@v4`; `taiki-e/install-action@3f74d7c16a4242f1c95561e98edc25d36adb4375 # v2` with `tool: cargo-deny, cargo-audit`; a step `cargo deny` that runs `cargo deny check`; a step `cargo audit` that runs `cargo audit`.
  - install-action installs the newest release of each tool on every run; on 2026-12-07 that was cargo deny 0.20.2.
  - runvil-cloud-providers pins every action by commit, so its job checks out with the pin its `ci` job uses, `actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2`.
  - The five repos also end with a job, `ci-green`, that fails when any other job failed, which gives them one check name for the whole run. A run fails when any of its jobs fails either way, so the four repos gain the new job alone.
- Modules and interfaces: None
- File and public API changes:
  - `deny.toml` at each repo's root, copied from runvil-plugin-web's. All four repos are BSL-1.0 (`LICENSE`, `Cargo.toml`), as runvil-plugin-web is, so its header comment and license rules apply as written. Two settings change:
    - `allow-git = []` in runvil-cloud-providers and runvil-plugin-api, whose `Cargo.lock` holds crates.io crates only, with a comment saying every dependency comes from crates.io. `allow-git = ["https://github.com/cppalliance/runvil-plugin-api"]`, with runvil-plugin-web's comment, in runvil-plugin-bashkit and runvil-plugin-std, which pin runvil-plugin-api by commit.
    - runvil-plugin-bashkit's license allow list adds `"bzip2-1.0.6"`, the license of `libbz2-rs-sys` 0.2.6. The Plugin gets it through `bzip2` 0.6.1, which the `bashkit` 0.21.0 crate depends on whatever its features. The Plugin turns off bashkit's default features and turns on `jq` alone (`runvil-plugin-bashkit/Cargo.toml`). runvil-workshop, which builds this Plugin, allows the same license already, and its comment above the entry (`runvil-workshop/deny.toml`) goes above this one: "The Rust port of libbzip2 (libbz2-rs-sys), which the `bzip2` crate builds on by default and bashkit, the shell of the bashkit Plugin, depends on for its `bzip2` command; a permissive BSD-style license."
  - The `supply-chain` job in `.github/workflows/ci.yml` of each repo.
  - `Cargo.lock` updates, each the first commit of its repo's pull request. runvil-cloud-providers' commit names both the advisory and the yank.
    - runvil-cloud-providers: `url` 2.5.8 to 2.5.9, which fixes RUSTSEC-2026-0592, a stack overflow in `Url::origin()` on nested `blob:` URLs. `pin-project-lite` 0.2.17, which its publisher yanked, moves to the newest 0.2 release.
    - runvil-plugin-bashkit: `url` 2.5.8 to 2.5.9.
    - In both repos `form_urlencoded` moves from 1.2.2 to 1.2.3 with `url`, as it did in runvil-gateway (commit `c3dcf65`). In runvil-cloud-providers, `reqwest` depends on `form_urlencoded` as well, and `cargo update -p url` alone leaves `url` at 2.5.8, so the command there names `form_urlencoded` too. `pin-project-lite` moves to 0.2.19.
- Data, persistence, failure, security, and privacy constraints: None

</implementation-contract>
<verification-contract>

## Testing Plan

cargo deny runs locally on each repo with its new `deny.toml` before the branches are pushed. Each pull request's CI then runs the new job with cargo audit, and after the four merges one All tests run covers all nine repos.

- Unit: None
- Integration and end-to-end:
  - Locally, before each branch is pushed, cargo deny 0.20.2 with the repo's new `deny.toml` prints `advisories ok, bans ok, licenses ok, sources ok`.
  - Each pull request's CI: the `supply-chain` job passes, `cargo audit` included, and the repo's other jobs pass as before.
  - After the merges, `GH_TOKEN=$(gh auth token) node tools/run-all-tests.mjs` in runvil reports all nine runs passed.
- Regression, security, and performance:
  - In runvil the `supply-chain` job took 20 seconds on 2026-12-03 and runs at the same time as the other jobs, so a CI run takes about as long as before.
- Exit criteria: the four pull requests are merged with the `supply-chain` job passing, and the All tests run reports all nine runs passed.

</verification-contract>
<decision-record>

## Decision Record

- Decisions:
  - Copy runvil-plugin-web's `deny.toml` and job. Three of the four repos are Plugin repos like it, and its job installs the same two tools as those of runvil, runvil-harness, and runvil-workshop; runvil-gateway installs cargo deny alone. Andrew asked for the plan on 2026-12-07: "yes, write the cargo deny plan".
  - Keep `cargo audit` beside `cargo deny`. Both read the advisory database, so cargo audit repeats one of cargo deny's four checks; four of the five repos run both, and dropping it from all nine is a separate change.
  - Put each lockfile update in its repo's pull request, as the commit before `deny.toml` and the job, so the new job passes on its first run and reviewers see the fix beside the check that needs it. Most earlier lockfile fixes in the Runvil repos went in through pull requests: 9 of the 11 before 2026-12-07, Vinnie Falco's `url` fix in runvil-gateway (#39) among them. Andrew decided this on 2026-12-07: "those already repos we're going to raise PRs for, so can't we just include it in those PRs?"
  - Allow `bzip2-1.0.6` in runvil-plugin-bashkit. bashkit depends on bzip2 whatever its features, and runvil-plugin-bashkit's Plugin wraps bashkit, so removing bzip2 would mean replacing the shell the Plugin offers. runvil-workshop's `deny.toml` allows this license for the same crate.
  - Keep one copy of this plan, in runvil-plugin-api's `plan/` folder, as the first commit of that repo's pull request, which opened first, as a draft. The other three pull requests opened the same day, before it merged, and link to the plan through it (cppalliance/runvil-plugin-api#11); Andrew asked for that on 2026-12-07: "Raise the remaining PRs and put them as open". In runvil, each plan arrived in the same pull request as the change it describes (the 104 merged pull requests, checked on 2026-12-07). Andrew chose this on 2026-12-07 ("go with option 2") over a pull request in runvil holding the plan alone, and over a copy of the plan in each of the four pull requests.
- Rejected alternatives:
  - `EmbarkStudios/cargo-deny-action` in place of `taiki-e/install-action`: the five repos use install-action, and with one install method a change to it is the same edit in all nine repos. Revisit if all nine move.
  - One reusable workflow that each repo calls: it adds a file that all nine pin and update together, for a job of four steps. Revisit if the nine copies of the job start to differ.
  - Checking advisories alone (`cargo deny check advisories`): the license check found the bzip2 license on its first run, and the full check holds the four repos to runvil-plugin-web's license and source rules.
- Assumptions, risks, and notes:
  - Risk: a maintainer who sees the job fail on an unchanged repo may read it as a broken check. The job log names the advisory and its fixed version, and the fix is a lockfile update or an `ignore` entry with its reason.
  - Note: results of 2026-12-07, with cargo deny 0.20.2 and runvil-plugin-web's `deny.toml` (with `allow-git = []` in runvil-cloud-providers and runvil-plugin-api), on each repo's `master` after the `serde_json` update: runvil-plugin-api and runvil-plugin-std pass; runvil-cloud-providers fails on RUSTSEC-2026-0592 (`url` 2.5.8) and the yanked `pin-project-lite` 0.2.17; runvil-plugin-bashkit fails on RUSTSEC-2026-0592 (`url` 2.5.8) and the `bzip2-1.0.6` license.
  - Note: on 2026-12-07 cargo deny 0.20.2 passed on all four `cargo-deny` branches: advisories ok, bans ok, licenses ok, sources ok.
  - Note: each pull request's CI is cargo audit's first run on these four repos; it was not installed locally.

### Deferred and Out of Scope

- Deferred: a daily scheduled run of the check in the three Plugin repos and the five others. Their CI runs on push, pull request, and by-hand start, so a new advisory shows there at the next push or All tests run. Revisit if a CI run fails on an advisory published more than a week before; the job log gives each advisory's date.
- Out of scope: removing cargo audit from the repos that run it.
- Out of scope: the ban on `serde_json`'s `preserve_order` feature, which runvil, runvil-harness, runvil-workshop, and runvil-gateway set so that JSON keeps sorted keys. runvil-plugin-web's `deny.toml` leaves it out, and runvil-workshop's check applies it to the Plugin repos' crates, which runvil-workshop builds from git (`allow-git` in `runvil-workshop/deny.toml`).

</decision-record>
<project-survey>

## Project Survey

None

</project-survey>
<execution-plan>

## Execution Instructions

- Work items:
  - In runvil-plugin-api, on a branch `cargo-deny` from `upstream/master`, commit this plan alone as `plan/2026-12-07-1-cargo-deny-in-four-repos.plan.md`. Then commit `deny.toml` (runvil-plugin-web's, with `allow-git = []`) and the `supply-chain` job. Run cargo deny 0.20.2 on the branch. With Andrew's yes, push the branch to his fork and open the pull request.
  - In runvil-cloud-providers, runvil-plugin-bashkit, and runvil-plugin-std, on a branch `cargo-deny` from `upstream/master`: in runvil-cloud-providers run `cargo update -p url -p form_urlencoded -p pin-project-lite`, and in runvil-plugin-bashkit `cargo update -p url`, and commit the update with a message that names its advisory, the yank in runvil-cloud-providers, and the version changes. Then commit `deny.toml` and the `supply-chain` job, with the plan's path and cppalliance/runvil-plugin-api#11 in the commit message. Run cargo deny 0.20.2 on each branch. With Andrew's yes, create the fork `rogers-andrew/runvil-cloud-providers`, push the three branches to Andrew's forks, and open the three pull requests.
  - After the four merges, run the All tests script and give Andrew its result.
- Dependencies and verification:
  - The four pull requests are open at the same time and can merge in any order; the other three link to the plan through cppalliance/runvil-plugin-api#11.
  - Each pull request goes to `master` when a reviewer has approved it and its CI has passed on its head: with Andrew's yes, `git push upstream cargo-deny:master`.

</execution-plan>
