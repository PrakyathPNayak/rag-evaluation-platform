//! Information Retrieval metrics for evaluating RAG retrieval quality.
//!
//! Implements standard IR metrics: NDCG, MRR, Precision\@K, and Recall\@K.
//! These are used by the evaluation pipeline to score retrieval results against
//! human relevance judgments.

/// Normalized Discounted Cumulative Gain at position k.
///
/// Uses the TREC-style DCG formulation: `DCG@k = Σ rel_i / log2(rank + 1)`
/// where rank is 1-based. This avoids division by zero at rank 1 (since
/// `log2(2) = 1`) without needing a special case for the first position.
///
/// Reference: Manning, Raghavan, Schütze. "Introduction to Information Retrieval", Ch. 8.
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

/// Compute DCG (Discounted Cumulative Gain) for the first `k` scores.
///
/// Formula: `DCG@k = Σ_{i=0}^{k-1} rel_i / log2(i + 2)`
///
/// The denominator `log2(i + 2)` comes from converting 0-based index `i`
/// to 1-based rank `r = i + 1`, then applying `log2(r + 1)`:
/// - i=0 (rank 1): log2(2) = 1.0
/// - i=1 (rank 2): log2(3) ≈ 1.585
/// - i=2 (rank 3): log2(4) = 2.0
fn dcg_at_k(scores: &[f64], k: usize) -> f64 {
    scores
        .iter()
        .take(k)
        .enumerate()
        .map(|(i, &rel)| {
            // rank = i + 1 (1-based), denom = log2(rank + 1) = log2(i + 2)
            let denom = (i as f64 + 2.0).log2();
            rel / denom
        })
        .sum()
}

/// Mean Reciprocal Rank: `1 / rank` of the first relevant result.
///
/// `relevant_positions` contains 1-based positions of relevant documents
/// in the ranked result list. Returns 0.0 if no relevant documents exist.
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
///
/// `relevant[i]` is `true` if the document at rank `i+1` is relevant.
pub fn precision_at_k(relevant: &[bool], k: usize) -> f64 {
    if k == 0 || relevant.is_empty() {
        return 0.0;
    }
    let k = k.min(relevant.len());
    let count = relevant.iter().take(k).filter(|&&r| r).count();
    count as f64 / k as f64
}

/// Recall at k: fraction of all relevant documents found in the top-k results.
///
/// `total_relevant` is the total number of relevant documents in the collection.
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

    // Edge case tests

    #[test]
    fn test_ndcg_nan_scores() {
        // NaN relevance should not crash
        let scores = vec![f64::NAN, 1.0, 2.0];
        let result = ndcg(&scores, 3);
        // Result may be NaN but should not panic
        let _ = result;
    }

    #[test]
    fn test_ndcg_negative_relevance() {
        let scores = vec![-1.0, -2.0, 0.0];
        let result = ndcg(&scores, 3);
        // Negative scores: DCG and IDCG both negative, ratio still valid
        assert!(result.is_finite());
    }

    #[test]
    fn test_ndcg_k_larger_than_results() {
        let scores = vec![3.0, 2.0];
        let result = ndcg(&scores, 100);
        // k should be clamped to scores.len()
        assert!((result - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_ndcg_all_same_relevance() {
        let scores = vec![1.0, 1.0, 1.0, 1.0];
        let result = ndcg(&scores, 4);
        // All same relevance → every ordering is ideal → NDCG = 1.0
        assert!((result - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_precision_all_relevant() {
        let relevant = vec![true, true, true];
        assert!((precision_at_k(&relevant, 3) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_precision_none_relevant() {
        let relevant = vec![false, false, false];
        assert!((precision_at_k(&relevant, 3)).abs() < 1e-9);
    }

    #[test]
    fn test_recall_k_larger_than_results() {
        let relevant = vec![true, false, true];
        assert!((recall_at_k(&relevant, 2, 100) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_mrr_zero_position() {
        // 0 is not a valid 1-based position
        assert_eq!(mrr(&[0]), 0.0);
    }
}
