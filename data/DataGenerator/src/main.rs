// This is a generator created with help of chatGPT to produce a large dataset of transactions for testing.
fn main() {
    let num_clients = 65_535; // change this to scale
    let mut tx_id = 1;

    println!("type,client,tx,amount");

    for client in 1..=num_clients {
        // deterministic amounts
        let d1 = (client * 100) as f64;
        let d2 = (client * 50) as f64;
        let w = (client * 30) as f64;

        let base = tx_id;

        // deposits
        println!("deposit,{},{},{}", client, base, d1);
        println!("deposit,{},{},{}", client, base + 1, d2);

        // withdrawal
        println!("withdrawal,{},{},{}", client, base + 2, w);

        // dispute (always on first deposit)
        println!("dispute,{},{},", client, base);

        // deterministic branch
        if client % 2 == 0 {
            println!("chargeback,{},{},", client, base);
        } else {
            println!("resolve,{},{},", client, base);
        }

        tx_id += 3;
    }
}
