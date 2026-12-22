use crate::algorithms::damerau::levenshtein;

struct BkNode {
    term_id: u32,
    doc_freq: u32,
    term: String,
    /// (távolság, gyermek node indexe a `nodes` vektorban)
    children: Vec<(u16, u32)>,
}

/// Burkhard-Keller metrikus fa (BK-Tree).
///
/// **Senior javítás**: Szigorúan a háromszög-egyenlőtlenséget teljesítő **Levenshtein**
/// metrikát használja (nem OSA-t!), így a `[d - r, d + r]` tartományon kívüli ágak
/// levágása 100%-osan pontos, nulla hamis negatívval.
pub struct BkTree {
    nodes: Vec<BkNode>,
}

impl BkTree {
    pub fn build(vocab: &[String], doc_freqs: &[u32]) -> Self {
        let mut tree = Self {
            nodes: Vec::with_capacity(vocab.len()),
        };
        for (idx, word) in vocab.iter().enumerate() {
            if word.len() >= 2 {
                let df = doc_freqs.get(idx).copied().unwrap_or(1);
                tree.insert(idx as u32, df, word);
            }
        }
        tree
    }

    fn insert(&mut self, term_id: u32, doc_freq: u32, word: &str) {
        if self.nodes.is_empty() {
            self.nodes.push(BkNode {
                term_id,
                doc_freq,
                term: word.to_string(),
                children: Vec::new(),
            });
            return;
        }

        let mut curr_idx = 0usize;
        loop {
            let d = levenshtein(&self.nodes[curr_idx].term, word) as u16;
            if d == 0 {
                return; // Már benne van
            }
            if let Some(&(_, next_idx)) = self.nodes[curr_idx]
                .children
                .iter()
                .find(|&&(dist, _)| dist == d)
            {
                curr_idx = next_idx as usize;
            } else {
                let new_idx = self.nodes.len() as u32;
                self.nodes.push(BkNode {
                    term_id,
                    doc_freq,
                    term: word.to_string(),
                    children: Vec::new(),
                });
                self.nodes[curr_idx].children.push((d, new_idx));
                return;
            }
        }
    }

    /// Megkeres minden olyan szót, amely `max_dist` Levenshtein-távolságon belül van.
    pub fn search(&self, query: &str, max_dist: usize) -> Vec<(u32, usize)> {
        if self.nodes.is_empty() {
            return Vec::new();
        }
        let mut raw_results: Vec<(u32, usize, u32)> = Vec::new();
        let mut stack = Vec::with_capacity(64);
        stack.push(0usize);

        while let Some(node_idx) = stack.pop() {
            let node = &self.nodes[node_idx];
            let d = levenshtein(&node.term, query);
            if d <= max_dist {
                raw_results.push((node.term_id, d, node.doc_freq));
            }
            let min_d = d.saturating_sub(max_dist) as u16;
            let max_d = (d + max_dist) as u16;

            for &(edge_d, child_idx) in &node.children {
                if edge_d >= min_d && edge_d <= max_d {
                    stack.push(child_idx as usize);
                }
            }
        }

        raw_results.sort_by_key(|&(tid, d, df)| (d, std::cmp::Reverse(df), tid));
        raw_results.into_iter().map(|(tid, d, _)| (tid, d)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bk_tree_matches_bruteforce_exactly() {
        let vocab: Vec<String> = vec![
            "vakbelgyulladas",
            "vakbel",
            "appendicitis",
            "apendicitis",
            "szivroham",
            "szivinfarktus",
            "cukorbetegseg",
            "vesegorcs",
            "tudogyulladas",
            "gyulladas",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        let dfs = vec![1u32; vocab.len()];
        let tree = BkTree::build(&vocab, &dfs);
        for query in ["vakbelgyuladas", "apendicitisz", "szivinfarkus", "tudogyuladas"] {
            let mut bk_res = tree.search(query, 2);
            bk_res.sort();

            let mut bf_res: Vec<(u32, usize)> = vocab
                .iter()
                .enumerate()
                .filter_map(|(i, w)| {
                    let d = levenshtein(w, query);
                    if d <= 2 {
                        Some((i as u32, d))
                    } else {
                        None
                    }
                })
                .collect();
            bf_res.sort();

            assert_eq!(bk_res, bf_res, "BK-Tree eltérés lekérdezésnél: {}", query);
        }
    }
}
