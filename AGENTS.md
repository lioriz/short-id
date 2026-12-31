# Instructions for agents

## GitHub Actions minutes

This repo is public, so runs on GitHub's standard runners are free. Larger runners always cost money:
don't use them without the owner's approval.

If the repo becomes private, its runs count towards the 2,000 free minutes a month that all private
repos of this account share. They start again on the 1st at 00:00 UTC, and every job is rounded up to
a full minute. Tell the owner this before the repo is made private.

Also while it is free:

- Test locally first.
- Push once per task.
- Don't rerun a failed job before you know why it failed.
- Ask the owner before any run of more than 30 minutes.
- Tell the owner which workflows waste minutes.
- Every workflow has `concurrency` with `cancel-in-progress`, and every job has `timeout-minutes`.
  `cancel-in-progress` is `true`, but `false` for releases, which must not stop halfway. If an
  existing workflow lacks one, tell the owner and don't change it before they agree.
