use tracing::{error, info, warn};
use tracing_subscriber::{fmt, EnvFilter};

#[derive(Debug)]
struct Task {
    id: u64,
    title: String,
    status: &'static str,
}

fn init_logging() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("p6_lab=info"));

    fmt().with_env_filter(filter).json().init();
}

fn create_task(title: &str) -> Result<Task, &'static str> {
    if title.trim().is_empty() {
        return Err("task title cannot be empty");
    }

    Ok(Task {
        id: 1,
        title: title.to_owned(),
        status: "todo",
    })
}

fn run() -> Result<(), &'static str> {
    let task = create_task("Read about structured logging")?;

    info!(task_id = task.id, task_title = %task.title, status = task.status, "task created");

    if task.status == "todo" {
        warn!(task_id = task.id, "task has not started yet");
    }

    Ok(())
}

fn main() {
    init_logging();

    if let Err(error_message) = run() {
        error!(error = error_message, "application failed");
        std::process::exit(1);
    }
}
