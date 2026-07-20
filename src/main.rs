use core::panic::PanicInfo;
#![no_std] //Unlinking from standard library
fn main() {
}
//setting up a function for sunction to call when there is a panis
#[panic_handler]//compiler-recognized marker that says: “This function is the panic handler.”
fn panic(_info:&PanicInfo)-> !{
    loop{}
}