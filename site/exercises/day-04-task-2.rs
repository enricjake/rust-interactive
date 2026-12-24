fn main() {
    let temperature = 72.5;
    temperature = 75.0; // INTENTIONAL ERROR: cannot assign twice to immutable variable (E0384)
    println!("Updated temperature: {temperature}");
}
