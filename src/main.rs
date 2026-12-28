use std::{
    env::args,
    fs::{self, File, OpenOptions},
    io::{self, prelude::*},
};

enum Command {
    Add(String),
    List,
    Remove(usize),
    Update(usize),
    Help,
}

fn parse_command(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let Some(name) = args.next() else {
        return Ok(Command::Help);
    };

    match name.as_str() {
        "add" => {
            let task = args.collect::<Vec<_>>().join(" ");

            if task.trim().is_empty() {
                Err("Enter a task to add: add <Task>".to_string())
            } else {
                Ok(Command::Add(task))
            }
        }

        "list" => Ok(Command::List),

        "remove" => Ok(Command::Remove(parse_arg_number(args.next())?)),

        "update" => Ok(Command::Update(parse_arg_number(args.next())?)),

        "" | "help" => Ok(Command::Help),

        _ => Err("Unknown Command".to_string()),
    }
}

fn parse_arg_number(args: Option<String>) -> Result<usize, String> {
    args.ok_or("Specify the task number")?
        .parse()
        .map_err(|_| "Enter a valid Number".to_string())
}

fn main() -> io::Result<()> {
    let command = match parse_command(args().skip(1)) {
        Ok(command) => command,
        Err(e) => {
            println!("{}", e);
            return Ok(());
        }
    };

    let file_path = "data.cmd_todo";
    let mut file = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(file_path)?;

    match command {
        // cmd add
        Command::Add(task) => {
            writeln!(&mut file, "[ ] {}", task)?;
            println!("New task is added!");
        }

        // cmd list
        Command::List => {
            let data = read_file(&mut file)?;
            println!("Tasks: ");

            if data.is_empty() {
                println!("No task");
            } else {
                for (i, task) in data.lines().enumerate() {
                    println!("{}: {}", i + 1, task);
                }
            }
        }

        // cmd remove
        Command::Remove(task_number) => {
            let data = read_file(&mut file)?;

            if task_number == 0 || task_number > data.lines().count() {
                println!("No Such Task Exists!");
                return Ok(());
            }

            let new_data: String = data
                .lines()
                .enumerate()
                .filter(|&(i, _)| i != task_number - 1)
                .map(|(_, d)| format!("{}\n", d))
                .collect();

            fs::write(file_path, new_data)?;
            println!("Task {} is removed!", task_number);
        }

        // cmd update
        Command::Update(task_number) => {
            let data = read_file(&mut file)?;

            if task_number == 0 || task_number > data.lines().count() {
                println!("No Such Task Exists!");
                return Ok(());
            }

            let mut complete_status = false;

            let new_data: String = data
                .lines()
                .enumerate()
                .map(|(i, line)| {
                    if i != task_number - 1 {
                        format!("{}\n", line)
                    } else if let Some(task) = line.strip_prefix("[ ]") {
                        complete_status = true;
                        format!("[x]{}\n", task)
                    } else if let Some(task) = line.strip_prefix("[x]") {
                        complete_status = false;
                        format!("[ ]{}\n", task)
                    } else {
                        format!("{}\n", line)
                    }
                })
                .collect();

            fs::write(file_path, new_data)?;

            println!(
                "Task {} is updated to {}!",
                task_number,
                if complete_status {
                    "complete"
                } else {
                    "incomplete"
                }
            );
        }

        // cmd help
        Command::Help => {
            println!("Todo Commands:");
            println!("\tadd: Add new task => add <Task>");
            println!("\tlist: List all tasks => list");
            println!("\tremove: Remove task => remove <Task Number>");
            println!(
                "\tupdate: Toggle a task between complete and incomplete => update <Task Number>"
            );
        }
    }

    Ok(())
}

fn read_file(file: &mut File) -> io::Result<String> {
    let mut data = String::new();
    file.read_to_string(&mut data)?;

    Ok(data)
}
