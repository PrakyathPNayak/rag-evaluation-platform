/// Normalized Discounted Cumulative Gain at position k.
pub fn ndcg(relevance_scores: &[f64], k: usize) -> f64 {
    if relevance_scores.is_empty() || k == 0 {
        return 0.0;
    }
    let k = k.min(relevance_scores.len());

    let dcg = dcg_at_k(relevance_scores, k);

    let mut ideal = relevance_scores.to_vec();
    ideal.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    let idcg = dcg_at_k(&ideal, k);

    if idcg == 0.0 {
        0.0
    } else {
        dcg / idcg
    }
}

fn dcg_at_k(scores: &[f64], k: usize) -> f64 {
    scores
        .iter()
        .take(k)
        .enumerate()
        .map(|(i, &rel)| {
            let rank = i as f64 + 2.0; // log2(i+2) since i is 0-indexed
            rel / rank.log2()
        })
        .sum()
}

/// Mean Reciprocal Rank: 1/rank of the first relevant result.
/// `relevant_positions` contains 1-based positions of relevant documents.
pub fn mrr(relevant_positions: &[usize]) -> f64 {
    if relevant_positions.is_empty() {
        return 0.0;
    }
    let min_pos = relevant_positions.iter().copied().min().unwrap_or(0);
    if min_pos == 0 {
        return 0.0;
    }
    1.0 / min_pos as f64
}

/// Precision at k: fraction of top-k results that are relevant.
pub fn precision_at_k(relevant: &[bool], k: usize) -> f64 {
    if k == 0 || relevant.is_empty() {
        return 0.0;
    }
    let k = k.min(relevant.len());
    let count = relevant.iter().take(k).filter(|&&r| r).count();
    count as f64 / k as f64
}

/// Recall at k: fraction of all relevant documents found in the top-k results.
pub fn recall_at_k(relevant: &[bool], total_relevant: usize, k: usize) -> f64 {
    if total_relevant == 0 || k == 0 || relevant.is_empty() {
        return 0.0;
    }
    let k = k.min(relevant.len());
    let found = relevant.iter().take(k).filter(|&&r| r).count();
    found as f64 / total_relevant as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ndcg_perfect() {
        // Already in ideal order
        let scores = vec![3.0, 2.0, 1.0, 0.0];
        let result = ndcg(&scores, 4);
        assert!(
            (result - 1.0).abs() < 1e-9,
            "perfect ranking should give NDCG=1.0, got {result}"
        );
    }

    #[test]
    fn test_ndcg_partial() {
        let scores = vec![0.0, 0.0, 3.0, 2.0];
        let result = ndcg(&scores, 4);
        assert!(
            result > 0.0 && result < 1.0,
            "imperfect ranking should give 0 < NDCG < 1, got {result}"
        );
    }

    #[test]
    fn test_ndcg_empty() {
        assert_eq!(ndcg(&[], 5), 0.0);
        assert_eq!(ndcg(&[1.0, 2.0], 0), 0.0);
    }

    #[test]
    fn test_ndcg_all_zero() {
        assert_eq!(ndcg(&[0.0, 0.0, 0.0], 3), 0.0);
    }

    #[test]
    fn test_mrr_first_position() {
        assert_eq!(mrr(&[1]), 1.0);
    }

    #[test]
    fn test_mrr_third_position() {
        assert!((mrr(&[3, 5]) - 1.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn test_mrr_empty() {
        assert_eq!(mrr(&[]), 0.0);
    }

    #[test]
    fn test_precision_at_k() {
        let relevant = vec![true, false, true, false, true];
        assert!((precision_at_k(&relevant, 3) - 2.0 / 3.0).abs() < 1e-9);
        assert!((precision_at_k(&relevant, 5) - 3.0 / 5.0).abs() < 1e-9);
    }

    #[test]
    fn test_precision_empty() {
        assert_eq!(precision_at_k(&[], 5), 0.0);
        assert_eq!(precision_at_k(&[true], 0), 0.0);
    }

    #[test]
    fn test_recall_at_k() {
        let relevant = vec![true, false, true, false, true];
        // 3 relevant total, 2 found in top 3
        assert!((recall_at_k(&relevant, 3, 3) - 2.0 / 3.0).abs() < 1e-9);
        // all found in top 5
        assert!((recall_at_k(&relevant, 3, 5) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_recall_empty() {
        assert_eq!(recall_at_k(&[], 5, 3), 0.0);
        assert_eq!(recall_at_k(&[true], 0, 3), 0.0);
    }
}
