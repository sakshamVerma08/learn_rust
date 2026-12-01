fn main() {
    let _number_list = vec![34,50,25,100,65];
    let _char_list = vec!['s','a','k','s','h','a','m'];    

    let number_list2 = vec![1,2,3,4,5];
    let char_list2 = vec!['f','j','r','g'];

    let res1 = generic_smallest(&number_list2);
    let res2 = generic_smallest(&char_list2);

    println!("Smallest number = {}\n", res1);
    println!(" Smallest char = {}\n" , res2);

    
}


fn generic_largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T{

    let mut largest = &list[0];

    for item in list{
        if item > largest{
            largest = item;
        }

    }

    largest
}


fn generic_smallest<T: std::cmp::PartialOrd>(list: &[T]) -> &T{
    let mut smallest = &list[0];


    for element in list{
        if element < smallest{
            smallest = element;
        }
    }

    smallest
}
    
