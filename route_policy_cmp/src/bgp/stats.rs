use super::*;

pub fn count_as_stats(bgp_lines: &mut [Line], query: &QueryDump) {
    let stats = bgp_lines
        .par_iter_mut()
        .map(|l| one_route_as_stats(l, query));
}

pub fn one_route_as_stats(line: &mut Line, query: &QueryDump) {
    use Report::*;
    line.compare.verbosity = Verbosity::ShowSkips;
    let reports = line.compare.check(query);
    let mut map = BTreeMap::new();
    for report in reports {
        let mut last_as = 0;
        let items = match report {
            Good(i) => i,
            Neutral(i) => i,
            Bad(i) => i,
        };
        for item in items {
            item_stats(item, &mut map, &mut last_as);
        }
    }
}

pub fn item_stats(item: ReportItem, map: &mut BTreeMap<usize, AsStats>, last_as: &mut usize) {
    use ReportItem::*;
    match item {
        Success(success) => success_stats(success, map, last_as),
        Skip(_) => todo!(),
        NoMatch(_) => todo!(),
        BadRpsl(_) => todo!(),
        Recursion(_) => todo!(),
    }
}

pub fn success_stats(
    success: SuccessType,
    map: &mut BTreeMap<usize, AsStats>,
    last_as: &mut usize,
) {
    use SuccessType::*;
    match success {
        Export(n, _) | ExportSingle(n) => map.entry(n).or_default().increment_export_ok(),
        Import(n, _) => map.entry(n).or_default().increment_import_ok(),
    }
    match success {
        Export(_, m) | Import(_, m) => *last_as = m,
        _ => (),
    }
}

pub fn skip_stats(
    skip: SkipReason,
    map: &mut BTreeMap<usize, AsStats>,
    last_as: &mut usize,
    ) {
    use SkipReason::*;
    match skip {
        FilterSetUnrecorded(_) => todo!(),
        AsRoutesUnrecorded(_) => todo!(),
        RouteSetUnrecorded(_) => todo!(),
        AsSetUnrecorded(_) => todo!(),
        AsSetRouteUnrecorded(_) => todo!(),
        AsRegexUnimplemented(_) => todo!(),
        SkippedNotFilterResult => todo!(),
        CommunityCheckUnimplemented(_) => todo!(),
        PeeringSetUnrecorded(_) => todo!(),
        SkippedExceptPeeringResult => todo!(),
        AsPathPairWithSet(_, _) => todo!(),
        AsPathWithSet(_) => todo!(),
        AutNumUnrecorded(_) => todo!(),
        ImportEmpty => todo!(),
        ExportEmpty => todo!(),
    }
}

/// Using [i32] so it is easy to put into a dataframe later.
#[derive(Debug, Default)]
pub struct AsStats {
    pub n_import_ok: i32,
    pub n_export_ok: i32,
    pub n_import_err: i32,
    pub n_export_err: i32,
    pub n_skip: i32,
}

impl AsStats {
    pub fn increment_import_ok(&mut self) {
        self.n_import_ok += 1;
    }

    pub fn increment_export_ok(&mut self) {
        self.n_export_ok += 1;
    }

    pub fn increment_import_err(&mut self) {
        self.n_import_err += 1;
    }

    pub fn increment_export_err(&mut self) {
        self.n_export_err += 1;
    }

    pub fn increment_skip(&mut self) {
        self.n_skip += 1;
    }
}
