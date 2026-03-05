use std::{
    io::{self, Write},
    process::exit,
    time::Duration,
};
use tokio::{process::Command, time::{Instant, timeout}};
extern crate nemo_metamorphic_testing as nmt;
use tokio::task::JoinSet;

#[tokio::main]
async fn main() {
    println!("Beginning Benchmark");
    let start_time = Instant::now();
    let timeout_mins = 10;
    let mut set = JoinSet::new();
    let first_seed = 7000000 + 12000;
    let num_runs = 4000;
    let mut seeds = (first_seed..first_seed + num_runs).into_iter();
    let num_parallel_threads = 8;
    for _ in 0..num_parallel_threads {
        let seed = seeds
            .next()
            .expect("less than num parallel threads seeds provided");
        set.spawn(do_step(seed, timeout_mins, num_runs, first_seed));
    }
    while let Some(res) = set.join_next().await {
        match res {
            Ok(_) => (),
            Err(j_err) => {
                println!("Join Error:");
                println!("{j_err}");
            }
        }
        match seeds.next() {
            None => {
                println!("Finished Benchmark!");
            }
            Some(seed) => {
                set.spawn(do_step(seed, timeout_mins, num_runs, first_seed));
            }
        }
    }
    set.join_all().await;
    let elapsed_time = start_time.elapsed();
    let secs = elapsed_time.as_secs();
    println!("Benchmark took {} secs a.k.a. {} mins a.k.a. {} hours",secs, secs / 60, secs / 360);
}

async fn do_step(seed: u64, timeout_mins: u64, num_runs : u64, first_seed: u64) {
    let name = seed - first_seed + 1;
    let trans_type = match seed % 3 {
        0 => nmt::transformations::transformation_types::TransformationTypes::EQU,
        1 => nmt::transformations::transformation_types::TransformationTypes::CON,
        2 => nmt::transformations::transformation_types::TransformationTypes::EXP,
        _ => {
            println!(
                "{name} - Somehow seed % 3 is not 0,1 or 2 but {}!",
                seed % 3
            );
            exit(1);
        }
    };

    println!("{name} - Step {} / {num_runs} - {trans_type}", name);
    // Command line to call nemo-metamorphic-testing because this is the only way to get it to timeout apparently
    let command = Command::new("/home/leo_repp/masterthesis/nemo/nemo-metamorphic-testing/target/release/nemo-metamorphic-testing")
             .arg(format!("--num"))
             .arg(format!("{}",seed % 100))
             .arg(format!("--seed"))
             .arg(format!("{seed}"))
             .arg(format!("--type"))
             .arg(format!("{}",trans_type))
             .arg(format!("--lean"))
             .arg(format!("-g"))
             .arg(format!("{}",seed%100))
             //.arg("-r ")
             .arg("-f")
             .arg(format!("/home/leo_repp/masterthesis/nemo/nemo-metamorphic-testing/examples/lime-trees/old-lime-trees.rls"))
             .arg(format!("MTF_old-lime-trees_{}_{}",seed,trans_type))
             .output();

    let output = match timeout(Duration::from_mins(timeout_mins), command).await {
        Err(time) => {
            println!("{name} - Timeout after {time}!");
            // Store statistics and that I timed out
            return;
        }
        Ok(res) => match res {
            Err(r) => {
                println!("{name} - Failed Call.");
                println!("{name} - {r}");
                return;
            }
            Ok(v) => v,
        },
    };

    //println!("{name} - Status: {}", output.status);
    
    let _ = io::stdout().write_all( &format!("{name} - ").into_bytes());
    //let _ = io::stderr().write_all(&format!("{name} - ").into_bytes());
    let _ = io::stdout().write_all( &output.stdout);
    let _ = io::stderr().write_all(&output.stderr);
}
