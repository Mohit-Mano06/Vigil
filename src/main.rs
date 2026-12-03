fn main() {
    let server_name = "Vigil";
    let total_ram: f64 = 8.0;
    let used_ram: f64 = 3.5;

    let available_ram = total_ram - used_ram;

    println!("Server name: {}", server_name);
    println!("Total RAM: {} GB", total_ram);
    println!("Used {} GB RAM", used_ram);
    println!("Available RAM: {} GB", available_ram);
}