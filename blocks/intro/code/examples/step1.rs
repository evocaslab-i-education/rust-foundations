//! Intro, step 1: the difference of two fixed numbers.

fn main() {
    let before: u32 = 1200;
    let after: u32 = 1340;
    println!("used {}", after - before);
}

#[cfg(test)]
mod tests {
    #[test]
    fn runs() {
        super::main();
    }
}
