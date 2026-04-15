//! Document chunking strategies for splitting text into retrieval units.
//!
//! Provides fixed-size character-based chunking and sentence-based chunking,
//! both with configurable overlap. Used by the evaluation pipeline to segment
//! documents before embedding and retrieval.

/// Split text into fixed-size chunks with optional overlap.
pub fn fixed_size_chunks(text: &str, chunk_size: usize, overlap: usize) -> Vec<String> {
    if text.is_empty() || chunk_size == 0 {
        return vec![];
    }
    let chars: Vec<char> = text.chars().collect();
    let step = if chunk_size > overlap {
        chunk_size - overlap
    } else {
        1
    };
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let end = (start + chunk_size).min(chars.len());
        let chunk: String = chars[start..end].iter().collect();
        if !chunk.is_empty() {
            chunks.push(chunk);
        }
        start += step;
        if end == chars.len() {
            break;
        }
    }
    chunks
}

/// Split text into sentence-based chunks, respecting a maximum size with overlap
/// counted in number of sentences.
///
/// Available for future use by the evaluation pipeline alongside [`fixed_size_chunks`].
pub fn sentence_chunks(text: &str, max_chunk_size: usize, overlap: usize) -> Vec<String> {
    if text.is_empty() || max_chunk_size == 0 {
        return vec![];
    }

    let sentences: Vec<&str> = split_sentences(text);
    if sentences.is_empty() {
        return vec![];
    }

    let step = if max_chunk_size > overlap {
        max_chunk_size - overlap
    } else {
        1
    };

    let mut chunks = Vec::new();
    let mut start = 0;

    while start < sentences.len() {
        let end = (start + max_chunk_size).min(sentences.len());
        let chunk = sentences[start..end].join(" ");
        if !chunk.is_empty() {
            chunks.push(chunk);
        }
        start += step;
        if end == sentences.len() {
            break;
        }
    }
    chunks
}

fn split_sentences(text: &str) -> Vec<&str> {
    let mut sentences = Vec::new();
    let mut last = 0;
    for (i, _) in text.match_indices(['.', '!', '?']) {
        let end = i + 1;
        let s = text[last..end].trim();
        if !s.is_empty() {
            sentences.push(s);
        }
        last = end;
    }
    // Remaining text
    let remaining = text[last..].trim();
    if !remaining.is_empty() {
        sentences.push(remaining);
    }
    sentences
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_size_no_overlap() {
        let chunks = fixed_size_chunks("abcdefghij", 3, 0);
        assert_eq!(chunks, vec!["abc", "def", "ghi", "j"]);
    }

    #[test]
    fn test_fixed_size_with_overlap() {
        let chunks = fixed_size_chunks("abcdefgh", 4, 2);
        assert_eq!(chunks, vec!["abcd", "cdef", "efgh"]);
    }

    #[test]
    fn test_fixed_size_empty() {
        assert!(fixed_size_chunks("", 5, 0).is_empty());
        assert!(fixed_size_chunks("hello", 0, 0).is_empty());
    }

    #[test]
    fn test_sentence_chunks_basic() {
        let text = "First sentence. Second sentence. Third sentence. Fourth sentence.";
        let chunks = sentence_chunks(text, 2, 0);
        assert_eq!(chunks.len(), 2);
        assert!(chunks[0].contains("First"));
        assert!(chunks[1].contains("Third"));
    }

    #[test]
    fn test_sentence_chunks_with_overlap() {
        let text = "A. B. C. D.";
        let chunks = sentence_chunks(text, 2, 1);
        assert_eq!(chunks.len(), 3);
        assert!(chunks[0].contains("A."));
        assert!(chunks[0].contains("B."));
        assert!(chunks[1].contains("B."));
        assert!(chunks[1].contains("C."));
    }

    #[test]
    fn test_sentence_chunks_empty() {
        assert!(sentence_chunks("", 5, 0).is_empty());
    }

    // Edge case tests

    #[test]
    fn test_fixed_size_unicode() {
        let text = "こんにちは世界🌍";
        let chunks = fixed_size_chunks(text, 3, 0);
        assert_eq!(chunks[0], "こんに");
        assert_eq!(chunks[1], "ちは世");
        assert_eq!(chunks[2], "界🌍");
    }

    #[test]
    fn test_fixed_size_very_long() {
        let text = "a".repeat(10_000);
        let chunks = fixed_size_chunks(&text, 100, 0);
        assert_eq!(chunks.len(), 100);
        assert!(chunks.iter().all(|c| c.len() == 100));
    }

    #[test]
    fn test_fixed_size_overlap_exceeds_chunk() {
        // When overlap >= chunk_size, step becomes 1
        let chunks = fixed_size_chunks("abcde", 2, 5);
        assert!(!chunks.is_empty());
        // Should still make progress (step = 1)
        assert!(chunks.len() >= 2);
    }

    #[test]
    fn test_fixed_size_single_char() {
        let chunks = fixed_size_chunks("a", 10, 0);
        assert_eq!(chunks, vec!["a"]);
    }

    #[test]
    fn test_sentence_no_punctuation() {
        let text = "no punctuation here";
        let chunks = sentence_chunks(text, 2, 0);
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0], "no punctuation here");
    }
}
