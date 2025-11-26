fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone(); // create a deep copy of s1
    let s3 = &s1; // create a reference to s1
    println!("s1 = {}, s2 = {}, s3 = {}", s1,s2, s3); 


    let mut m1 = String::from("hello");
    let m2 = &m1; 

    m2.push_str(", world!!");
    println!("{}", m1)
}
