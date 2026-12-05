fn main() {
    let greeting: &str = "안녕";
	let mut message = String::from("오늘 날씨: ");
	message.push_str("비 하루종일 온다");
	println!("{greeting} ! {message}");

	let city = "서울";
	println!("바이트 수:{}", city.len());
	println!("글자 수:{}", city.chars().count());
	println!("ABC의 바이트 수:{}", "ABC".len());
	println!("가나다의 바이트 수:{}", "가나다".len());

	let raw = " all day rain ";
	let trimmed = raw.trim();
	println!("[{raw}] -> [{trimmed}]");
	println!("대문자: {}", trimmed.to_uppercase());
	println!("Rain 이 들어있나요? {}", trimmed.contains("rain"));
	println!("바꾸기 : {}", trimmed.replace("rain", "snow"));
	println!("앞 세 바이트:{}", &city[0..3]);
	
	let line = "서울,60,127";
	let parts: Vec<&str> = line.split(',').collect();
	let name = parts[0];
	let nx: i32 = parts[1].parse().unwrap();
	let ny: i32 = parts[2].parse().unwrap();
	println!("지역 : {name}, 격자 : ({nx},{ny})");
	println!("좌표를 더하면: {}", nx + ny );

	let line = "부산,98,76";
	let parts: Vec<&str> = line.split(',').collect();
	let name = parts[0];
	let nx: i32 = parts[1].parse().unwrap();
	let ny: i32 = parts[2].parse().unwrap();
	println!("지역 : {name}, 격자 : ({nx},{ny})");
	println!("좌표를 더하면: {}", nx + ny );

	let email = "kim@example.com";
	let emailParts: Vec<&str> = email.split('@').collect();
	println!("id:{}, domain:{}", emailParts[0] , emailParts[1]);
}
