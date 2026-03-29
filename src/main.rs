use std::process::Command;
use std::io::{self, Write};

fn shutdown() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("shutdown")
        .args(&["/s", "/t", "0"])
        .output()?;
    
    if output.status.success() {
        println!("Компьютер выключается...");
    } else {
        eprintln!("Ошибка выключения: {}", String::from_utf8_lossy(&output.stderr));
    }
    
    Ok(())
}

fn restart() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("shutdown")
        .args(&["/r", "/t", "0"])
        .output()?;
    
    if output.status.success() {
        println!("Компьютер перезагружается...");
    } else {
        eprintln!("Ошибка перезагрузки: {}", String::from_utf8_lossy(&output.stderr));
    }
    
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Выберите действие:");
    println!("1. Выключить компьютер");
    println!("2. Перезагрузить компьютер");
    print!("Введите номер действия (1 или 2): ");
    
    io::stdout().flush()?;
    
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    
    match input.trim() {
        "1" => shutdown()?,
        "2" => restart()?,
        _ => println!("Неверный выбор"),
    }
    
    Ok(())
}

