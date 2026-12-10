use std::io;
use std::io::Write;
use std::cmp::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("===숫자맞추기게임===");
    loop {
        play_game();
        let answer = read_input("한판더? (y/n): ");
        if answer != "y" {
            break;
        }
    }
    
    println!("게임 종료");
}

fn play_game() {
    println!("게임중");
    let secret = make_secret();
    println!("len:{}", secret);
    
    let mut tries = 0;
    println!("1부터 100 사이 숫자");
    
    loop {
        let input = read_input("숫자입력");
        
        let guess: u32 = match input.parse() {
            Ok(number) => number,
            Err(_) => {
                println!("숫자만 입력");
                continue;
            }
        };
        
        if guess < 1 || guess > 100 {
            println!("1부터 100 사이의 숫자여야 합니다.");
            continue;
        }
        
        tries += 1;
        match guess.cmp(&secret) {
            Ordering::Less => println!("더 큰 수"),
            Ordering::Greater => println!("더 작은 수"),
            Ordering::Equal => {
                println!("정답입니다. {tries}번 만에 맞춤");
                break;
            }
        }
    }
    
}

fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("화면에 쓰지 못했습니다.");
    
    let mut line = String::new();
    io::stdin()
    .read_line(&mut line)
    .expect("입력을 읽지 못함");
    
    line.trim().to_string()
}

fn make_secret() -> u32 {
    let now = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .expect("컴퓨터시계 오류");
    
    now.subsec_micros() % 100 + 1
}