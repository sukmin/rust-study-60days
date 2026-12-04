fn main() {
    let a = 17;
	let b = 5;
println!("{a} + {b} = {}", a + b);
println!("{a} - {b} = {}", a - b);
println!("{a} * {b} = {}", a * b);
println!("{a} / {b} = {}", a / b);
println!("{a} % {b} = {}", a % b);
println!("17.0 / 5.0 = {}", 17.0 / 5.0);

let total = 10.5;
let days = 3;
let arverage =total / days as f64;

println!("평균 : {arverage}");
println!("3.9 as i32 = {}", 3.9 as i32);

let temperature = 3.5;
let raining = true;
println!("영하인가? {}", temperature < 0.0);
println!("춥고 비까지 오나? {}", temperature < 5.0 && raining);
println!("춥거나 비가 오나? {}", temperature < 5.0 || raining);
println!("비가 안 오나? {}", !raining);

let big: i32 = i32::MAX;
println!("i32의 최댓값 : {big}");
println!("checked_add:{:?}", big.checked_add(1));
println!("wrapping_add: {}", big.wrapping_add(1));
//println!("real: {}", big + 1);

let celsius = 25.0;
let fahrenherit = celsius * 9.0 / 5.0 + 32.0;
println!("섭씨 {celsius}도 = 화씨 {fahrenherit}도");

let morning = 3.0;
let noon = 9.5;
let evening = 5.5;
let mean = (morning + noon + evening) / 3.0;
println!("평균기온:{mean}도");

let t = 30.0;
let h = 70.0;
let discomfort = 0.81 * t + 0.01* h * (0.99 * t - 14.3) + 46.3;
println!("불쾌지수 : {discomfort:.5}");
}
