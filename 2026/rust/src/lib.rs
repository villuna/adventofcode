use clap::Parser;
use colored::{ColoredString, Colorize};
use std::{fmt::Display, time::Instant};

pub mod parsers;

#[macro_export]
macro_rules! days_decl {
    ($daymap_name:ident : $($ds:literal),*) => {
        $( ::paste::paste!{
            mod [< day $ds >];
            use [< day $ds >]::*;
        })*

        static $daymap_name: ::std::sync::LazyLock<::std::collections::HashMap<usize, fn(String, &mut ::aoc::AOContext)>> = ::std::sync::LazyLock::new(|| {
            let mut map: ::std::collections::HashMap<usize, fn(String, &mut ::aoc::AOContext)> = ::std::collections::HashMap::new();
            $( map.insert($ds, ::paste::paste!{ [< day $ds >] });)*
            map
        });
    }
}

#[derive(Parser)]
pub struct Args {
    /// the day to solve
    pub day: usize,
    /// time solutions and print the benchmark with the result
    #[arg(short)]
    pub time: bool,
}

pub struct AOContext {
    start: Instant,
    now: Instant,
    laps: Vec<(&'static str, f64)>,
    time: bool,
}

impl AOContext {
    pub fn new(time: bool) -> AOContext {
        AOContext {
            start: Instant::now(),
            now: Instant::now(),
            laps: Vec::with_capacity(20),
            time,
        }
    }

    pub fn parsing_done(&mut self) {
        self.lap("parsing");
    }

    pub fn part1_done(&mut self) {
        self.lap("part 1");
    }

    pub fn part2_done(&mut self) {
        self.lap("part 2");
    }

    pub fn both_done(&mut self) {
        self.lap("solving");
    }

    pub fn lap(&mut self, lap_name: &'static str) {
        if self.time {
            self.laps
                .push((lap_name, self.now.elapsed().as_secs_f64() * 1000.0));
            self.now = Instant::now();
        }
    }

    pub fn display_results<P1: Display, P2: Display>(&mut self, p1: P1, p2: P2) {
        println!(
            "{} {p1}\n{} {p2}",
            "part 1:".bright_black().bold(),
            "part 2:".yellow().bold()
        );
        self.print_times();
    }

    fn print_times(&self) {
        if self.time {
            let mut total = 0.;
            println!();

            for (name, time) in self.laps.iter() {
                println!("{name} took {}", format_time(*time));
                total += time;
            }

            println!();
            println!("In total, it took {} to solve", format_time(total));
        }
    }
}

fn format_time(millis: f64) -> ColoredString {
    // I know negative time is impossible but it can't hurt to be correct right
    if millis.abs() < 0.5 {
        let us = millis * 1000.0;
        format!("{us:.2} μs").purple()
    } else if millis.abs() < 500.0 {
        let text = format!("{millis:.2} ms");
        if millis.abs() < 100.0 {
            text.green()
        } else {
            text.yellow()
        }
    } else {
        let text = format!("{millis:.2} ms ({:.2} s)", millis / 1000.0);
        if millis < 1000.0 {
            text.yellow()
        } else {
            text.red()
        }
    }
}
