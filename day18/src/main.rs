trait Notifier {
    fn send(&self, message: &str);

    fn send_alert(&self, region:&str, temp:f64) {
        let message = format!("{region} 현재 {temp}도");
        self.send(&message);
    }
}

struct ConsoleNotifier;

impl Notifier for ConsoleNotifier {
    fn send(&self, message: &str) {
        println!("[화면] {message}");
    }
}

struct FileNotifier {
    path: String,
}

impl Notifier for FileNotifier {
    fn send(&self, message: &str) {
        println!("[파일 {}] {message}", self.path);
    }
}

fn send_twice(notifier: &impl Notifier, message: &str) {
    notifier.send(message);
    notifier.send(message);
}

fn send_all(list: &[Box<dyn Notifier>], message: &str) {
    for notifier in list {
        notifier.send(message);
    }
}

struct ColdWatcher {
    limit: f64,
    notifier: Box<dyn Notifier>,
}

impl ColdWatcher {
    fn check(&self, region: &str, temp: f64) {
        if temp <= self.limit {
            self.notifier.send_alert(region, temp);
        }
    }
}

fn main() {
    let console = ConsoleNotifier;
    let file = FileNotifier { path: String::from("alerts.txt") };

    println!("1");
    send_twice(&console, "비가 옵니다");
    send_twice(&file, "비가 옵니다");

    println!("2");
    let list: Vec<Box<dyn Notifier>> = vec![
        Box::new(ConsoleNotifier),
        Box::new(FileNotifier { path: String::from("alerts.txt") }),
    ];
    send_all(&list, "눈이 옵니다");

    println!("3");
    let watcher = ColdWatcher {
        limit: -10.0,
        notifier: Box::new(FileNotifier { path: String::from("cold.txt") }),
    };
    watcher.check("서울", -12.5);
    watcher.check("부산", 2.0);
}
