//! A downstream consumer that depends on `report` alone, outside its workspace.

pub fn summary(entries: &[i64]) -> String {
    report::render(entries)
}
