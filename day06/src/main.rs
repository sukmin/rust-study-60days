fn main() {
    let temp = 3;
	let humid = 45;
	let code = 1;

	if temp < 5 {
		println!("옷차림: 두꺼운 외투");
	} else if temp < 20 {
		println!("옷차림: 겉옴");
	} else {
		println!("옷차림: 반팔");
	}


	let clothes = if temp < 5 {
		"옷차림: 두꺼운 외투"
	} else if temp < 20 {
		"옷차림: 겉옴"
	} else {
		"옷차림: 반팔"
	};
	
	println!("clothes:{clothes}");

	if temp <0 && code != 0 {
		println!("길이 얼 수 있어요.");
	} else {
		println!("빙판 걱정은 없어요.");
	}

	let sky = match code {
	0 => "비나눈이 오지 않습니다",
	1 => "비가 옵니다",
	_ => "알수없습니다",
	};

	println!("강수 코드:{code}: {sky}");

	let feeling = match humid {
		0..=30 => "건조",
		31..=60 => "쾌적",
		_ => "습함",
	};

	println!("습도 {humid}%: {feeling}");
}
