fn edges_between_undirected<N>(
    nodes: &NodeSlab<N>,
    source: DinoNodeId,
    target: DinoNodeId,
) -> impl Iterator<Item = DinoEdgeId> + '_ {
    let source = nodes.get(source);
    let target = nodes.get(target);

    source
        .and_then(|source| target.map(|target| (source, target)))
        .into_iter()
        .flat_map(|(source, target)| source.closures.edges_between_undirected(&target.closures))
}
