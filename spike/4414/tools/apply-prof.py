"""Apply the AET-WO-4414 (1) profile instrumentation to one scratch tree.

Usage: python3 -I apply-prof.py <tree>. Each replacement must match exactly
once, or nothing is written.
"""
import pathlib
import sys

tree = pathlib.Path(sys.argv[1]) / "crates/aethelgard-eda/src"
EDITS = {
    "lib.rs": [("pub mod pour;\n", "pub mod pour;\npub mod prof;\n")],
    "route.rs": [
        # search: count calls and expansions
        (
            """    ) -> Option<Vec<Node>> {
        if self.over() {
            return None;
        }
        // Each source is priced and seeded""",
            """    ) -> Option<Vec<Node>> {
        crate::prof::bump(&crate::prof::SEARCHES);
        if self.over() {
            return None;
        }
        // Each source is priced and seeded""",
        ),
        (
            """            if f != c + h(node) {
                continue;
            }
            self.work += 1;""",
            """            if f != c + h(node) {
                continue;
            }
            crate::prof::bump(&crate::prof::EXPANDS);
            self.work += 1;""",
        ),
        # route_measured: S5 start
        (
            """        work_bound: Some(limit),
    };
    let grid = Grid::new(board.outline).ok_or_else(|| {""",
            """        work_bound: Some(limit),
    };
    let ptag = crate::prof::tag(rung);
    crate::prof::take(&crate::prof::SEARCHES);
    crate::prof::take(&crate::prof::EXPANDS);
    let pt = std::time::Instant::now();
    let grid = Grid::new(board.outline).ok_or_else(|| {""",
        ),
        (
            """    if let Some((reference, pads)) = r.exhausted.clone() {""",
            """    crate::prof::line(&ptag, "S5_router_new", pt, &format!("nets={} order={}", nets.len(), order.len()));
    let pt = std::time::Instant::now();
    if let Some((reference, pads)) = r.exhausted.clone() {""",
        ),
        (
            """    let mut queue: VecDeque<usize> = order
        .iter()
        .copied()
        .filter(|i| !paired.contains(i))
        .collect();
    let mut ripups = 0;
    let zones = loop {
        while let Some(net) = queue.pop_front() {""",
            """    crate::prof::line(&ptag, "S6_pairs", pt, &format!("work={} searches={}", r.work, crate::prof::take(&crate::prof::SEARCHES)));
    let mut queue: VecDeque<usize> = order
        .iter()
        .copied()
        .filter(|i| !paired.contains(i))
        .collect();
    let mut ripups = 0;
    let (mut s7, mut s8) = (std::time::Duration::ZERO, std::time::Duration::ZERO);
    let (mut w7, mut w8, mut rounds, mut routes) = (0u64, 0u64, 0u64, 0u64);
    let (mut q7, mut e7) = (0u64, 0u64);
    let zones = loop {
        rounds += 1;
        let t7 = std::time::Instant::now();
        let wq = r.work;
        while let Some(net) = queue.pop_front() {""",
        ),
        (
            """            loop {
                let p = &pads[net];
                let result = if stitched.contains(&net) {""",
            """            loop {
                routes += 1;
                let p = &pads[net];
                let result = if stitched.contains(&net) {""",
        ),
        (
            """        // Each stitched net's fill must be one piece holding its vias.
        let mut split = None;""",
            """        s7 += t7.elapsed();
        w7 += r.work - wq;
        q7 += crate::prof::take(&crate::prof::SEARCHES);
        e7 += crate::prof::take(&crate::prof::EXPANDS);
        let t8 = std::time::Instant::now();
        let wz = r.work;
        // Each stitched net's fill must be one piece holding its vias.
        let mut split = None;""",
        ),
        (
            """        let Some((g, by)) = split else {
            break if board.stack.has_planes() {""",
            """        s8 += t8.elapsed();
        w8 += r.work - wz;
        let Some((g, by)) = split else {
            break if board.stack.has_planes() {""",
        ),
        (
            """    let routed = Routed {
        segments: r.segments(),""",
            """    crate::prof::line(&ptag, "S7_net_queue", std::time::Instant::now() - s7, &format!("work={w7} searches={q7} expands={e7} net_routes={routes} rounds={rounds} ripups={ripups}"));
    crate::prof::line(&ptag, "S8_zone_loop", std::time::Instant::now() - s8, &format!("work={w8} fill_searches={}", crate::prof::take(&crate::prof::SEARCHES)));
    let pt = std::time::Instant::now();
    let routed = Routed {
        segments: r.segments(),""",
        ),
        (
            """    r.work += judge_work(board, &routed);
    if r.over() {""",
            """    let jw = judge_work(board, &routed);
    r.work += jw;
    crate::prof::line(&ptag, "S9a_segments_judge_work", pt, &format!("judge_work={jw} segments={} vias={}", routed.segments.len(), routed.vias.len()));
    if r.over() {""",
        ),
        (
            """    check(board, &routed).map_err(|why| fail("", why))?;
    connectivity(board, &routed).map_err(|why| fail("", why))?;
    pairs(board, &routed).map_err(|why| fail("", why))?;
    Ok((routed, r.work))""",
            """    let pt = std::time::Instant::now();
    check(board, &routed).map_err(|why| fail("", why))?;
    crate::prof::line(&ptag, "S9b_check", pt, "");
    let pt = std::time::Instant::now();
    connectivity(board, &routed).map_err(|why| fail("", why))?;
    crate::prof::line(&ptag, "S9c_connectivity", pt, "");
    let pt = std::time::Instant::now();
    pairs(board, &routed).map_err(|why| fail("", why))?;
    crate::prof::line(&ptag, "S9d_pairs", pt, &format!("work_total={}", r.work));
    Ok((routed, r.work))""",
        ),
    ],
    "pcb.rs": [
        (
            """    rung: Option<route::Rung>,
) -> Result<String, EmitError> {
    let mut layers = vec![Sx::atom("layers")];""",
            """    rung: Option<route::Rung>,
) -> Result<String, EmitError> {
    let ptag = rung.map_or_else(|| "none".to_owned(), crate::prof::tag);
    let pt = std::time::Instant::now();
    let mut layers = vec![Sx::atom("layers")];""",
        ),
        (
            """    let routed = rung
        .map(|rung| route::route_with(&board, rung).map_err(unroutable))
        .transpose()?;""",
            """    crate::prof::line(&ptag, "S4_join_part_of", pt, "");
    let pt = std::time::Instant::now();
    let routed = rung
        .map(|rung| route::route_with(&board, rung).map_err(unroutable))
        .transpose()?;
    crate::prof::line(&ptag, "S5_S9_route_with", pt, "");
    let pt = std::time::Instant::now();""",
        ),
        (
            """    out.push(Sx::node("embedded_fonts", &["no"]));
    Ok(sexpr::write(&Sx::List(out)))
}""",
            """    out.push(Sx::node("embedded_fonts", &["no"]));
    let text = sexpr::write(&Sx::List(out));
    crate::prof::line(&ptag, "S10_copper_write", pt, &format!("bytes={}", text.len()));
    Ok(text)
}""",
        ),
    ],
    "schematic.rs": [
        (
            """    moves: &[crate::pcb::Move],
) -> Result<Emission, EmitError> {
    let Placed {""",
            """    moves: &[crate::pcb::Move],
) -> Result<Emission, EmitError> {
    let pt0 = std::time::Instant::now();
    let Placed {""",
        ),
        (
            """    let (board, ladder) = if ruled {
        let (board, ladder) = laddered(spec, solved, table, &stack, footprints, outline)?;
        // `AET-WO-4310` (4), ruled D6: the rung and the pour step the board
        // was built at, recorded in the board, where `extract` reads them.
        (with_ladder_record(&board, &ladder)?, Some(ladder))""",
            """    let pt = std::time::Instant::now();
    let (board, ladder) = if ruled {
        let (board, ladder) = laddered(spec, solved, table, &stack, footprints, outline)?;
        crate::prof::line("emit", "ladder_total", pt, &format!("rung={} pour={:?}", ladder.rung, ladder.pour.as_ref().map(|p| p.0)));
        let pt = std::time::Instant::now();
        // `AET-WO-4310` (4), ruled D6: the rung and the pour step the board
        // was built at, recorded in the board, where `extract` reads them.
        let rec = with_ladder_record(&board, &ladder)?;
        crate::prof::line("emit", "S13a_ladder_record", pt, "");
        (rec, Some(ladder))""",
        ),
        (
            """    Ok(Emission {
        schematic: write_sheet(&spec.project_name, &parts, &rails)?,""",
            """    let pt = std::time::Instant::now();
    let e = Emission {
        schematic: write_sheet(&spec.project_name, &parts, &rails)?,""",
        ),
        (
            """        board,
        ladder,
        notes: stack.notes.clone(),
    })
}""",
            """        board,
        ladder,
        notes: stack.notes.clone(),
    };
    crate::prof::line("emit", "S13b_sheet_bom", pt, "");
    crate::prof::line("emit", "emit_moved_total", pt0, &format!("project={} moves={} ruled={ruled}", spec.project_name, moves.len()));
    Ok(e)
}""",
        ),
        (
            """    spec.validate().map_err(EmitError::InvalidSpecification)?;
    let (parts, rails) = design(spec, solved, table)?;""",
            """    let pt = std::time::Instant::now();
    spec.validate().map_err(EmitError::InvalidSpecification)?;
    let (parts, rails) = design(spec, solved, table)?;""",
        ),
        (
            """    let (footprints, outline) =
        crate::pcb::placed(&spec.project_name, &parts, &stack, moves, bound)?;
    Ok(Placed {""",
            """    crate::prof::line("emit", "S1_validate_design_stack", pt, &format!("parts={}", parts.len()));
    let pt = std::time::Instant::now();
    let (footprints, outline) =
        crate::pcb::placed(&spec.project_name, &parts, &stack, moves, bound)?;
    crate::prof::line("emit", "S2_placed", pt, &format!("outline_mm={}x{}", (outline.x1 - outline.x0) / 1_000_000, (outline.y1 - outline.y0) / 1_000_000));
    Ok(Placed {""",
        ),
        (
            """) -> Result<(String, Ladder), EmitError> {
    let lines = match crate::extract::lines(spec, solved, table) {""",
            """) -> Result<(String, Ladder), EmitError> {
    let pt = std::time::Instant::now();
    let lines = match crate::extract::lines(spec, solved, table) {""",
        ),
        (
            """    let max_of = |net: &str| {
        spec.net_constraints""",
            """    crate::prof::line("emit", "S3_extract_lines", pt, "");
    let max_of = |net: &str| {
        spec.net_constraints""",
        ),
        (
            """    for step in 0..=steps {
        // placed once ([`place`]); each rung routed on its own thread, its""",
            """    for step in 0..=steps {
        let pts = std::time::Instant::now();
        // placed once ([`place`]); each rung routed on its own thread, its""",
        ),
        (
            """        // each rung's text, figures and buck copper, at its index; `None`
        // where it did not route
        let mut judged: Vec<Option<Judged>> = Vec::new();
        for result in routed {""",
            """        crate::prof::line(&format!("s{step}"), "step_threads_wall", pts, &format!("routed_ok={}", routed.iter().filter(|r| r.is_ok()).count()));
        let ptj = std::time::Instant::now();
        // each rung's text, figures and buck copper, at its index; `None`
        // where it did not route
        let mut judged: Vec<Option<Judged>> = Vec::new();
        for result in routed {""",
        ),
        (
            """            let read = crate::extract::read(&text, stack).map_err(EmitError::LadderRefused)?;
            let figures: Vec<Figure> = crate::extract::bound(&read, &lines)""",
            """            let ptr = std::time::Instant::now();
            let read = crate::extract::read(&text, stack).map_err(EmitError::LadderRefused)?;
            crate::prof::line(&format!("s{step}r{}", judged.len()), "S11_extract_read", ptr, "");
            let ptr = std::time::Instant::now();
            let figures: Vec<Figure> = crate::extract::bound(&read, &lines)""",
        ),
        (
            """            judged.push(Some((text, figures, areas)));
        }""",
            """            crate::prof::line(&format!("s{step}r{}", judged.len()), "S12_bound_joined", ptr, "");
            judged.push(Some((text, figures, areas)));
        }
        crate::prof::line(&format!("s{step}"), "step_judge_serial", ptj, "");""",
        ),
    ],
}

out = {}
for name, edits in EDITS.items():
    p = tree / name
    s = p.read_text()
    for old, new in edits:
        n = s.count(old)
        if n != 1:
            sys.exit(f"{name}: {n} matches for {old[:60]!r}")
        s = s.replace(old, new)
    out[p] = s
for p, s in out.items():
    p.write_text(s)
print("applied", len(out), "files")
