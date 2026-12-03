const MAX_HUMIDITY: u32 = 100;

fn main() {
	let region = "서울";
	let temperature: f64 = 3.5;
	let humidity: u32 = 45;
	let raininig: bool = false;
	let grade: char = 'A';

	println!("지역: {region}");
	println!("기온: {temperature}도");
	println!("습도: {humidity}% (최대 {MAX_HUMIDITY}%)");
	println!("비가 오나요? {raininig}");
	println!("공기 등급: {grade}");

let mut visitors = 0;
println!("조회 수: {visitors}");
visitors = visitors + 1;
visitors = visitors + 1;
println!("조회 수 : {visitors}");

let temperature = temperature + 1.0;
println!("한 시간 뒤 기온: {temperature}도");

println!("{}의 기온은 {}도, 습도는 {}%입니다.", region, temperature, humidity);


let mut x = 5;
    x = x + 1;
    println!("{x}");

let humidity2: u32 = 45;
	println!("{humidity2}");
}