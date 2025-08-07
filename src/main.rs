// use std::io;
fn main() {
   
//     println!("please enter a number");
//    let mut fib_num  = String::new();
//    io::stdin()
//    .read_line(&mut fib_num).expect("failed to read the line");

   

//    let new_fib_num:i32 = fib_num.trim().parse().expect("please enter a number");
//    println!("enter the number {new_fib_num}");

//    if new_fib_num==0 {
//     println!("{new_fib_num}");
//    }
//    if new_fib_num == 1{
//     println!("{new_fib_num}");
//    }
//    else{
//         println!("fib_num is : {}", (new_fib_num-1) + (new_fib_num-2));
//    }
{
   let s1: String = String::from("let's");
   let s2: String =  s1;

   println!("{s2}, get rusty....");

   let x1 = String::from("hii");
   let x2 = x1.clone();
   println!("{}",x2);

   println!("{x1}");

   let mut a1 = String::from("something something...");
   a1 = String::from("something new...");
   println!("{} is coming!",a1);

   let var1 = String::from("blah blah blah");
   let var2 = var1.clone();
   println!("{}",var2);
};
}
