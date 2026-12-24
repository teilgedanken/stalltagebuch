---
name: merge
description: >-
  Carry out a merge only when the user has explicitly requested that their changes be merged. Do not invoke for review, preparation, passing checks, or skill installation alone. Applies to the stalltagebuch repository and its GitHub repository teilgedanken/stalltagebuch.
disable-model-invocation: true
metadata:
  delta-action: land
---

# Merge changes in stalltagebuch

Carry out the requested merge end to end. An explicit invocation for merging is the required intent: do not ask the user to confirm the merge again. Stop only for an unresolved scope question, an unmet project or repository requirement, a failed or unverifiable check, or another genuine blocker. This workflow applies to `teilgedanken/stalltagebuch`; the current default branch is `main`.

## 1. Establish scope and protect existing work

1. Inspect the current branch and working tree, including staged, unstaged, and untracked files; inspect relevant diffs and recent commits. Match each intended change to the user's merge request. The current checkout may contain uncommitted work.
2. Preserve every unrelated edit and untracked file. Never stage everything blindly, discard user changes, use `git reset --hard`, or force-push. If intended changes cannot be separated safely from unrelated work, ask a focused scope question and do not proceed with those changes.
3. Check the configured Git remote and confirm that it points to `teilgedanken/stalltagebuch` without exposing any embedded credentials. Confirm GitHub CLI availability and authentication at execution time; do not assume the current machine's tools or credentials will be present. If the necessary access is missing, stop and explain the blocker.
4. Re-read applicable project instructions, contribution guidance, and any current pull-request template. No `CONTRIBUTING` guide, PR template, CLA/DCO/sign-off requirement, changelog requirement, or mandatory review count was found during setup. Do not turn that finding into a permanent assumption: honor any applicable requirements found at execution time, including requirements for human-authored submission text or first-time contributions.

## 2. Check destination rules and choose the branch

1. Confirm the repository's current default branch and inspect all active rulesets and protections applying to it, including pull-request requirements, required reviews, required status checks, merge queue requirements, and allowed merge methods. During setup, `main` had an active ruleset requiring pull requests, with no minimum approval count or required status checks; merge, squash, and rebase were allowed. Re-check these settings rather than relying on that snapshot.
2. Use a topic branch and a pull request targeting the current default branch. Never push directly to the protected destination branch. If the requested changes already have a suitable branch or pull request, continue using it rather than creating a duplicate.
3. If the current branch is the default branch and the requested work is only in safe-to-carry local edits, create a descriptive topic branch without disturbing the working tree. Commit only the requested files and changes, after inspecting the staged diff. Use descriptive commit and PR titles; no project-specific commit format was found.
4. Publish the topic branch and open or update its pull request using the authenticated GitHub tooling. Use any repository-provided PR template and satisfy its applicable fields. Do not create release tags or GitHub Releases unless the explicit request also includes a release.
5. Prefer a merge commit, matching recent project practice and the current repository settings. If the live destination settings no longer permit it, stop and ask which permitted strategy to use rather than silently changing the approved strategy.

## 3. Validate the requested changes

Run only checks appropriate to the change, while honoring the project instructions:

- For Rust changes, run `cargo fmt` as specified in `.github/copilot-instructions.md` (formatting checklist, item 6). Inspect the resulting diff and include only formatting changes that belong to the requested work; do not overwrite or stage unrelated edits.
- Run `./build_android.sh --release` for Android validation, as directed by `.github/copilot-instructions.md` (Build & Workflow, item 17). The script accepts `--release` (`build_android.sh`, argument handling at lines 85–117). Do not substitute direct `dx build`; the project instructions prohibit it.
- For Linux desktop changes, also run `./run_linux.sh` as directed by `.github/copilot-instructions.md` (Build & Workflow, item 18). The script selects the host target and desktop feature and starts the app (`run_linux.sh`, lines 4–19). If the execution environment cannot perform this required smoke test, report that limitation and do not claim it passed.
- The project instructions say the user will perform Android emulator testing. Do not claim emulator validation based on a build. If the change requires that manual validation before merge and no result is available, pause for the result.
- Do not run unit tests, `cargo test`, or `cargo check`; the project instructions prohibit them. Do not invent test commands when the project has no implemented tests.

A successful local build or smoke test is not a substitute for repository-required remote checks. The current workflow files define no pull-request-triggered CI: `.github/workflows/build-android.yml` runs for version tags or manual dispatch, and `.github/workflows/docker-builder.yml` runs for changes to its Dockerfile on `main` or manual dispatch. Re-check the current workflow definitions at execution time and do not dispatch release workflows as a substitute for PR checks.

## 4. Review requirements and verify checks for the exact PR head

1. Ensure the PR contains the intended changes and targets the correct default branch. Honor any live review requirements, required discussion resolution, contribution checks, or additional-approval rules. During setup, the active ruleset had no minimum required review count but did include an extra-approval rule for unattributed changes; follow it whenever it applies.
2. Identify the exact PR head commit and enumerate every check required by the active destination rules. Verify that every required check for that exact head has completed successfully before merging. Pending, failing, missing, stale, or unverifiable required checks are blockers. Do not treat local validation, an earlier commit's status, an empty check list, or a started workflow as proof that required checks passed.
3. If required checks are not configured, still inspect the PR's available check results and complete the applicable local validation above. Do not invent CI requirements, but do not describe an unavailable or skipped required check as passing.
4. Resolve conflicts automatically only when the intended result is clear from the requested change and surrounding code. Preserve unrelated work. If intent is ambiguous, resolution would overwrite unrelated work, or a conflict remains, stop and ask the user to decide. Never force-push or bypass a failing rule to get past a conflict or check.
5. If any required check fails or cannot be verified, report the specific blocker and leave the PR unmerged. Do not bypass repository rules or treat approval to merge as permission to waive checks.

## 5. Merge and confirm the destination state

1. Once applicable project requirements and all required checks for the exact PR head are satisfied, merge the PR using the approved merge-commit strategy and the repository's supported GitHub workflow. Do not use a bypass or force operation. If GitHub blocks the merge because a newly applicable rule is unmet, stop and report it rather than weakening the rule.
2. Confirm that GitHub reports the PR as merged, record the resulting merge commit, fetch the destination branch, and verify that the merge commit is present in that branch. Do not report success merely because a branch was pushed, a PR was opened, or checks were started.
3. Leave unrelated local and remote work untouched. If any blocker prevents the merge, state plainly that the changes have not merged and identify what remains to be resolved.
