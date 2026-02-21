use std::env;
use std::io::{self, BufRead};

/// Computes the prime factors of a 64-bit unsigned integer using trial division.
fn factorize(mut n: u64) -> Vec<u64> {
    let mut factors = Vec::new();
    
    // 0 and 1 have no prime factors
    if n <= 1 {
        return factors;
    }

    // Extract all factors of 2
    while n % 2 == 0 {
        factors.push(2);
        n /= 2;
    }

    // Extract odd factors up to the square root of n
    let mut i = 3;
    while i * i <= n {
        while n % i == 0 {
            factors.push(i);
            n /= i;
        }
        i += 2;
    }

    // If n is a prime number greater than 2, add it to factors
    if n > 2 {
        factors.push(n);
    }

    factors
}

/// Parses a string into a number, factorizes it, and prints the result.
fn process_and_print(num_str: &str) {
    match num_str.parse::<u64>() {
        Ok(n) => {
            let factors = factorize(n);
            let factors_str: Vec<String> = factors.iter().map(|f| f.to_string()).collect();
            
            if factors_str.is_empty() {
                println!("{}:", n);
            } else {
                println!("{}: {}", n, factors_str.join(" "));
            }
        }
        Err(_) => {
            eprintln!("factor: '{}': is not a valid positive integer", num_str);
        }
    }
}

fn main() {
    // Collect command line arguments, skipping the program name
    let args: Vec<String> = env::args().skip(1).collect();

    if !args.is_empty() {
        // Process arguments if provided
        for arg in args {
            process_and_print(&arg);
        }
    } else {
        // Fall back to reading from standard input
        let stdin = io::stdin();
        for line in stdin.lock().lines() {
            if let Ok(line) = line {
                for word in line.split_whitespace() {
                    process_and_print(word);
                }
            }
        }
    }
}