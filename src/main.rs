fn q_rsqrt(number: f32) -> f32{
    const THREEHALFS: f32 = 1.5;
    let x2: f32 = number * 0.5;
    let mut y = number;
    let mut i = y.to_bits();
    i = 0x5f3759df - ( i >> 1);
    y = f32::from_bits(i);
    y = y * (THREEHALFS - (x2 * y * y));
    y
}

fn main() {
    let result = q_rsqrt(4.0);
    println!("{}", result.to_string());
}
