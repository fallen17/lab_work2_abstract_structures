mod hashSet;

use std::env;
use std::process;

fn main() {
    let mut args = env::args().peekable();
    let program_name = args.next().unwrap_or_else(|| String::from("program"));

    let mut filename = String::new();
    let mut query = String::new();

    while let Some(arg) = args.next() {
        if arg == "--file" {
            if let Some(val) = args.next() {
                filename = val;
            }
        } else if arg == "--query" {
            while let Some(next_arg) = args.peek() {
                if next_arg.starts_with('-') {
                    break;
                }
                if !query.is_empty() {
                    query.push(' ');
                }
                query.push_str(&args.next().unwrap());
            }
        }
    }

    if filename.is_empty() || query.is_empty() {
        eprintln!(
            "Использование: {} --file <путь> --query '<команда> <ключ> [значение]'",
            program_name
        );
        process::exit(1);
    }

    let mut table = hashSet::new(1009);
    table.load_from_file(&filename);

    let mut parts = query.split_whitespace();
    let command = parts.next().unwrap_or("");
    let key = parts.next().unwrap_or("");
    let value = parts.next().unwrap_or("");

    match command {
        "HSET" | "ADD" => {
            if key.is_empty() || value.is_empty() {
                eprintln!("Ошибка: необходимо указать ключ и значение");
                process::exit(1);
            }
            table.add(key, value);
            table.save_to_file(&filename);
            println!("OK: ['{}' -> '{}'] сохранено.", key, value);
        }
        "HDEL" | "DEL" => {
            if key.is_empty() {
                eprintln!("Ошибка: не указан ключ для удаления");
                process::exit(1);
            }
            if table.del(key) {
                table.save_to_file(&filename);
                println!("OK: Ключ '{}' удален.", key);
            } else {
                println!("INFO: Ключ '{}' не найден.", key);
            }
        }
        "HGET" | "GET" => {
            if key.is_empty() {
                eprintln!("Ошибка: не указан ключ для поиска");
                process::exit(1);
            }
            match table.get(key) {
                Some(found_value) => println!("{}", found_value),
                None => println!("INFO: Ключ '{}' не найден.", key),
            }
        }
        _ => {
            eprintln!("Неизвестная команда: {}", command);
            process::exit(1);
        }
    }
}