# Metrics Reference

This document describes the IR (Information Retrieval) metrics computed by the evaluation pipeline.

All metrics are implemented in `server/src/metrics.rs`.

## NDCG (Normalized Discounted Cumulative Gain)

**What it measures:** How well the ranking places highly relevant documents near the top.

**Formula (TREC-style):**

```
DCG@k  = Σ_{i=1}^{k} rel_i / log₂(i + 1)
NDCG@k = DCG@k / IDCG@k
```

Where `IDCG@k` is the DCG of the ideal (perfectly sorted) ranking.

**Range:** [0, 1] where 1.0 means perfect ranking.

**Example:**

Given relevance scores in ranked order: `[3, 2, 0, 1]`, k=4:

```
DCG  = 3/log₂(2) + 2/log₂(3) + 0/log₂(4) + 1/log₂(5)
     = 3/1.0 + 2/1.585 + 0/2.0 + 1/2.322
     = 3.0 + 1.262 + 0.0 + 0.431
     = 4.693

IDCG = 3/1.0 + 2/1.585 + 1/2.0 + 0/2.322  (ideal order: [3,2,1,0])
     = 3.0 + 1.262 + 0.5 + 0.0
     = 4.762

NDCG = 4.693 / 4.762 = 0.986
```

**Reference:** Manning, Raghavan, Schütze. *Introduction to Information Retrieval*, Chapter 8.

## MRR (Mean Reciprocal Rank)

**What it measures:** How quickly the first relevant document appears.

**Formula:**

```
MRR = 1 / rank_of_first_relevant
```

**Range:** (0, 1] where 1.0 means the first result is relevant.

**Example:**

If the first relevant document is at position 3: `MRR = 1/3 = 0.333`

## Precision@K

**What it measures:** The fraction of the top-k results that are relevant.

**Formula:**

```
Precision@k = |relevant ∩ top_k| / k
```

**Range:** [0, 1] where 1.0 means all top-k results are relevant.

**Example:**

Top-5 results: `[relevant, not, relevant, not, relevant]`
```
Precision@3 = 2/3 = 0.667
Precision@5 = 3/5 = 0.600
```

## Recall@K

**What it measures:** The fraction of all relevant documents found in the top-k.

**Formula:**

```
Recall@k = |relevant ∩ top_k| / |total_relevant|
```

**Range:** [0, 1] where 1.0 means all relevant documents were retrieved.

**Example:**

3 relevant documents exist. Top-5 results contain 2 of them:
```
Recall@5 = 2/3 = 0.667
```

## Aggregate Metrics

The evaluation pipeline computes per-query metrics and then averages them across
all queries to produce aggregate metrics:

- `avg_ndcg` — mean NDCG across all queries
- `avg_mrr` — mean MRR across all queries
- `avg_precision` — mean Precision@K across all queries
- `avg_recall` — mean Recall@K across all queries
