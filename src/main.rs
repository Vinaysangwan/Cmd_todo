use std::{
	io::{self, prelude::*},
	fs::{self, OpenOptions},
	env::args,
};

fn main() -> io::Result<()> {
	let mut args = args();
	let _ = args.next();

	let Some(command) = args.next() else {
		println!("Todo Commands:");
		println!("\tadd: Add new task => add <Task>");
		println!("\tlist: List all tasks => list");
		println!("\tremove: Remove task => remove <Task Number>");
		println!("\tupdate: Update a task from complete to incomplete => update <Task Number>");
		return Ok(())
	};

	let file_path = "data.cmd_todo";
	let mut file = OpenOptions::new()
		.read(true)
		.append(true)
		.create(true)
		.open(file_path)?;

	match command.as_str() {
		// add cmd
		"add" => {
			let data = args.collect::<Vec<String>>().join(" ");

			if data.trim().is_empty() {
				println!("Enter a task to add: add <Task>");
				return Ok(());
			}

			writeln!(&mut file, "[ ] {}", data)?;
			println!("New task is added!");
		},

		// list cmd
		"list" => {
			let mut data = String::new();
			file.read_to_string(&mut data)?;
			println!("Tasks: ");

			if data.is_empty() {
				println!("No task");
			} else {
				for (i, task) in data.lines().enumerate() {
					println!("{}: {}", i+1, task);
				}
			}
		},

		// remove cmd
		"remove" => {
			let Some(number) = args.next() else {
				println!("Specifiy line task number also!");
				return Ok(());
			};

			let Ok(number) = number.parse::<usize>() else {
				println!("Remove Command Requires a valid number");
				return Ok(());
			};

			let mut data = String::new();
			file.read_to_string(&mut data)?;

			let data_lines = data.lines();
			if number <= 0 || number > data_lines.clone().count() {
				println!("No Such Task Exist!");
				return Ok(());
			}

			let new_data: String = data_lines
				.enumerate()
				.filter(|&(i, _)| i != number - 1)
				.map(|(_, d)| format!("{}\n", d))
				.collect();

			fs::write(file_path, new_data)?;
			println!("Task {} is removed!", number);
		},

		// update cmd
		"update" => {
			let mut data = String::new();
			file.read_to_string(&mut data)?;

			let Some(number) = args.next() else {
				println!("Enter the task number to update it");
				return Ok(());
			};

			let Ok(number) = number.parse::<usize>() else {
				println!("To update the task enter a valid number");
				return Ok(());
			};

			let data_lines = data.lines();
			if number <= 0 || number > data_lines.clone().count() {
				println!("No Such Task Exists!");
				return Ok(());
			}

			let new_data: String = data_lines
				.enumerate()
				.map(|(i, line)| {
					if i != number - 1 {
						format!("{}\n", line)
					} else if let Some(task) = line.strip_prefix("[ ]") {
						format!("[x]{}\n", task)
					} else if let Some(task) = line.strip_prefix("[x]") {
						format!("[ ]{}\n", task)
					} else {
						format!("{}\n", line)
					}
				})
				.collect();

			fs::write(file_path, new_data)?;

			println!("Task {} is updated!", number);
		},

		"" => {
			println!("Todo Commands:");
			println!("\tadd: Add new task => add <Task>");
			println!("\tlist: List all tasks => list");
			println!("\tremove: Remove task => remove <Task Number>");
			println!("\tupdate: Update a task from complete to incomplete => update <Task Number>");
		}

		_ => println!("Unknown Command")
	}

	Ok(())
}
