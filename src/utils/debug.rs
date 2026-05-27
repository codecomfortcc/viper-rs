pub fn debug_log(message: &str) {
    #[cfg(debug_assertions)]
    println!("[DEBUG] {}", message);
}
