# P6 lab

This project follows `p6.md`, one unit at a time.

## Unit 1: logging

The first exercise uses `tracing` and `tracing-subscriber` to emit structured JSON logs for a task lifecycle.

Run it with:

```bash
RUST_LOG=p6_lab=info cargo run
```

The important distinction is that the log message is stable (`task created`) while the useful changing values are structured fields such as `task_id`, `task_title`, and `status`.
