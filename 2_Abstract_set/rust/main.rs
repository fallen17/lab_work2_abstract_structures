mod hashSet;

use hashSet::HashSet;
use std::env;
use std::process;

fn main() {
    let mut args = env::args();
    let program_name = args.next().unwrap_or_else(|| String::from("program"));

    let mut filename = String::new();
    let mut query = String::new();

    while let Some(arg) = args.next() {
        if arg == "--file" {
            if let Some(val) = args.next() {
                filename = val;
            }
        } else if arg == "--query" {
            if let Some(val) = args.next() {
                query = val;
            }
        }
    }

    if filename.is_empty() || query.is_empty() {
        eprintln!(
            "Использование: {} --file <путь> --query '<команда> <значение>'",
            program_name
        );
        process::exit(1);
    }

    let mut set = HashSet::new(1009);
    set.load_from_file(&filename);

    let mut parts = query.split_whitespace();
    let command = parts.next().unwrap_or("");
    let value = parts.next().unwrap_or("");

    match command {
        "SETADD" => {
            if value.is_empty() {
                eprintln!("Ошибка: не указано значение для добавления");
                process::exit(1);
            }
            if set.add(value) {
                set.save_to_file(&filename);
                println!("OK: Элемент '{}' добавлен.", value);
            } else {
                println!("INFO: Элемент '{}' уже присутствует в множестве.", value);
            }
        }
        "SETDEL" => {
            if value.is_empty() {
                eprintln!("Ошибка: не указано значение для удаления");
                process::exit(1);
            }
            if set.del(value) {
                set.save_to_file(&filename);
                println!("OK: Элемент '{}' удален.", value);
            } else {
                println!("INFO: Элемент '{}' не найден.", value);
            }
        }
        "SET_AT" => {
            if value.is_empty() {
                eprintln!("Ошибка: не указано значение для проверки");
                process::exit(1);
            }
            if set.contains(value) {
                println!("true");
            } else {
                println!("false");
            }
        }
        _ => {
            eprintln!("Неизвестная команда: {}", command);
            process::exit(1);
        }
    }
}