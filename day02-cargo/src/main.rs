use std::time::Instant;

fn main() {
	println!("소스 코드가 실행 파일이 되었습니다.");
	println!("1+2={}", 1+2);

	let start = Instant::now();
	let mut sum: u64 = 0;
	let mut i: u64 = 1;
	while i<= 300_000_000 {
		if i%3 == 0 {
			sum += i;
		}
		i += 1;
	}

	println!("3의 배수를 모두 더한 값:{sum}");
	println!("걸린 시간: {:?}", start.elapsed());rr
}