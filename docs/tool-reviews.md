# Tool reviews

The gate tools taken from the family standard (paranoid-typescript, `tools/rust`), at the commit the
Dockerfile pins (AD-7). `rust-checks tool-reviews` refuses a pin with no review here. They are built into the
build image and never into the crate.

## 5a8147f19e31cc54417c7ba9dce738c72fc3e8ab

From: none
Ran: nothing new here. Mainsheet pins this commit, read all of its source, and proved it with its own planted bugs; the
review is in its `docs/tool-reviews.md`. This repository began as a part of Mainsheet and is kept by the same session.
Found: nothing.
