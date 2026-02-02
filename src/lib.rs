mod genarator;
pub fn print_random_number(){
    let n = genarator::gen_ran();
    println!("Random u8: {}", n);
}