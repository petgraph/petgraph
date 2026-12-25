#![feature(test)]

extern crate test;

use petgraph::algo::{kosaraju_scc, tarjan_scc, TarjanScc};
use petgraph::graph::DiGraph;
use rand::{rngs::StdRng, Rng, SeedableRng};
use test::Bencher;

// Bound the recursion depth even when Tarjan follows the entire cycle.
const N: u32 = 1024;

fn random_graph(nodes: u32, probability: f64) -> DiGraph<(), ()> {
    let mut rng = StdRng::from_seed([42; 32]);
    let mut g = DiGraph::new();
    for _ in 0..nodes {
        g.add_node(());
    }
    for i in g.node_indices() {
        for j in g.node_indices() {
            if i != j && rng.gen_bool(probability) {
                g.add_edge(i, j, ());
            }
        }
    }
    g
}

fn dag() -> DiGraph<(), ()> {
    DiGraph::from_edges((1..N).map(|i| ((i - 1) / 2, i)))
}

// Close each block of the path into a cycle, leaving one-way edges between blocks.
fn cycles(size: u32) -> DiGraph<(), ()> {
    let path = (1..N).map(|i| (i - 1, i));
    let back_edges = (0..N).step_by(size as usize).map(|i| (i + size - 1, i));
    DiGraph::from_edges(path.chain(back_edges))
}

macro_rules! bench_scc {
    ($name:ident, $graph:expr) => {
        mod $name {
            use super::*;

            #[bench]
            fn kosaraju(bench: &mut Bencher) {
                let g = $graph;
                bench.iter(|| kosaraju_scc(&g));
            }

            #[bench]
            fn tarjan(bench: &mut Bencher) {
                let g = $graph;
                bench.iter(|| tarjan_scc(&g));
            }

            #[bench]
            fn tarjan_reused(bench: &mut Bencher) {
                let g = $graph;
                let mut tarjan = TarjanScc::new();
                bench.iter(|| {
                    // Collect the same output as the two convenience functions.
                    let mut sccs = Vec::new();
                    tarjan.run(&g, |scc| sccs.push(scc.to_vec()));
                    sccs
                });
            }
        }
    };
}

bench_scc!(sparse, random_graph(N, 3.0 / N as f64));
bench_scc!(dense, random_graph(256, 0.5));
bench_scc!(dag, dag());
bench_scc!(one_cycle, cycles(N));
bench_scc!(many_cycles, cycles(32));
