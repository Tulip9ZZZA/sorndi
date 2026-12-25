use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseKind {
    Single,
    Multiple,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuizScoringRule {
    AllOrNothing,
    PartialCredit,
}

/// Infers multiple-choice response mode whenever two or more options are marked correct.
pub fn infer_response_kind(correct_indices: &[usize]) -> ResponseKind {
    let unique: BTreeSet<usize> = correct_indices.iter().copied().collect();
    if unique.len() >= 2 {
        ResponseKind::Multiple
    } else {
        ResponseKind::Single
    }
}

/// Scores a single quiz item into `[0.0, 1.0]`.
/// Returns `0.0` if `correct` is empty. Partial credit applies only to multi-select items
/// and clamps `(hits - misses) / total_correct` to `[0.0, 1.0]`.
pub fn evaluate_item(correct: &[usize], selected: &[usize], rule: QuizScoringRule) -> f64 {
    let correct_set: BTreeSet<usize> = correct.iter().copied().collect();
    if correct_set.is_empty() {
        return 0.0;
    }
    let selected_set: BTreeSet<usize> = selected.iter().copied().collect();
    let kind = infer_response_kind(correct);

    if kind == ResponseKind::Single || rule == QuizScoringRule::AllOrNothing {
        return if selected_set == correct_set {
            1.0
        } else {
            0.0
        };
    }

    let hits = selected_set.intersection(&correct_set).count() as f64;
    let misses = selected_set.difference(&correct_set).count() as f64;
    let total = correct_set.len() as f64;
    ((hits - misses) / total).clamp(0.0, 1.0)
}

/// Scales average per-item scores to `[0.0, max_points]` for aggregate class tallies.
/// Never stores per-student answer logs (preserves SORNDI privacy rule).
pub fn aggregate_quiz_score(item_scores: &[f64], max_points: f64) -> f64 {
    if item_scores.is_empty() || !max_points.is_finite() || max_points <= 0.0 {
        return 0.0;
    }
    let sum: f64 = item_scores
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 1.0))
        .sum();
    let avg = sum / item_scores.len() as f64;
    (avg * max_points).clamp(0.0, max_points)
}
