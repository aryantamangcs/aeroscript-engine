use crate::common::{CoverageSummary, Position, Sector, SectorId};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SearchExecutor {
    sectors: Vec<Sector>,
    coverage: HashMap<SectorId, CoverageSummary>,
    position: Position,
}

impl SearchExecutor {
    pub fn new(sectors: Vec<Sector>) -> Self {
        let coverage = sectors
            .iter()
            .map(|sector| {
                (
                    sector.id.clone(),
                    CoverageSummary {
                        sector_id: sector.id.clone(),
                        percent: 0.0,
                        covered_cells: 0,
                        total_cells: 0,
                    },
                )
            })
            .collect();

        Self {
            sectors,
            coverage,
            position: Position { x: 0, y: 0 },
        }
    }

    pub fn sectors(&self) -> &[Sector] {
        &self.sectors
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn update_position(&mut self, position: Position) {
        self.position = position;
    }

    pub fn update_coverage(&mut self, sector_id: &SectorId, covered_cells: u32, total_cells: u32) {
        let percent = if total_cells == 0 {
            0.0
        } else {
            (covered_cells as f32 / total_cells as f32) * 100.0
        };

        self.coverage.insert(
            sector_id.clone(),
            CoverageSummary {
                sector_id: sector_id.clone(),
                percent,
                covered_cells,
                total_cells,
            },
        );
    }

    pub fn coverage_summaries(&self) -> Vec<CoverageSummary> {
        self.coverage.values().cloned().collect()
    }
}
