use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "todo", version, about = "A simple CLI todo application")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new todo item
    Add {
        /// The todo description
        description: String,

        /// Priority level (1-3)
        #[arg(short, long, default_value = "1")]
        priority: u8,
    },

    /// List all todo items
    List {
        /// Show completed items
        #[arg(short, long)]
        all: bool,
    },

    /// Mark a todo as done
    Done {
        /// The todo ID to mark as done
        id: usize,
    },

    /// Remove a todo item
    Remove {
        /// The todo ID to remove
        id: usize,
    },
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Todo {
    id: usize,
    description: String,
    completed: bool,
    priority: u8,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let mut todos = load_todos()?;

    match cli.command {
        Commands::Add {
            description,
            priority,
        } => {
            let id = if todos.is_empty() {
                1
            } else {
                todos.last().unwrap().id + 1
            };
            let todo = Todo {
                id,
                description,
                completed: false,
                priority,
            };
            todos.push(todo);
            save_todos(&todos)?;
            println!("Added todo: {} (priority: {})", description, priority);
        }
        Commands::List { all } => {
            for todo in &todos {
                if all || !todo.completed {
                    let status = if todo.completed { "✓" } else { " " };
                    println!(
                        "[{}] {} - {} (priority: {})",
                        status, todo.id, todo.description, todo.priority
                    );
                }
            }
        }
        Commands::Done { id } => {
            if let Some(todo) = todos.iter_mut().find(|t| t.id == id) {
                todo.completed = true;
                save_todos(&todos)?;
                println!("Marked todo {} as done", id);
            } else {
                println!("Todo with id {} not found", id);
            }
        }
        Commands::Remove { id } => {
            if let Some(pos) = todos.iter().position(|t| t.id == id) {
                todos.remove(pos);
                save_todos(&todos)?;
                println!("Removed todo {}", id);
            } else {
                println!("Todo with id {} not found", id);
            }
        }
    }

    Ok(())
}

fn load_todos() -> Result<Vec<Todo>> {
    let path = PathBuf::from("todos.json");
    if path.exists() {
        let content = std::fs::read_to_string(&path)?;
        let todos: Vec<Todo> = serde_json::from_str(&content)?;
        Ok(todos)
    } else {
        Ok(Vec::new())
    }
}

fn save_todos(todos: &[Todo]) -> Result<()> {
    let path = PathBuf::from("todos.json");
    let content = serde_json::to_string_pretty(todos)?;
    std::fs::write(&path, content)?;
    Ok(())
}
