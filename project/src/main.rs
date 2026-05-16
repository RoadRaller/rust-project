
fn large(list : &[i32]) -> usize{
    let mut x = 0;
    let mut index = 0;
    for i in 0..list.len(){
        println!("{}",list[i]);
        if x < list[i]{
            x = list[i];
            index = i;
        }
    }
    println!("largest: {}",x);
    println!("index: {}",index);
    return index
}


fn sort(list : &mut [i32]){

    
    for i in 0..list.len(){
        let index = list.len() - 1 - i;
        
        let big = large(&list[..=index]);

        let temp = list[big];
        list[big] = list[index];
        list[index] = temp;
        
    }
    println!("{:?}",list)
}


fn main() {
    let message = "hello world";
    println!( "{}",message);
    let mut x = vec![1,3,2,4];
    sort(&mut x)

    
}
