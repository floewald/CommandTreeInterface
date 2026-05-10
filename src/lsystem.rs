use std::collections::HashMap;

use rand::rngs::StdRng;
use rand::RngExt;

pub struct WeightedRule {
    pub successor: String,
    pub weight: f64,
}

pub struct LSystem {
    pub axiom: String,
    pub rules: HashMap<char, Vec<WeightedRule>>,
}

impl LSystem {
    pub fn new(axiom: &str) -> Self {
        Self {
            axiom: axiom.to_string(),
            rules: HashMap::new(),
        }
    }

    /// Return all successor strings for a symbol (for testing).
    #[cfg(test)]
    pub fn rules_for(&self, symbol: char) -> Vec<&str> {
        self.rules
            .get(&symbol)
            .map(|rs| rs.iter().map(|r| r.successor.as_str()).collect())
            .unwrap_or_default()
    }

    pub fn add_rule(&mut self, symbol: char, successor: &str, weight: f64) {
        self.rules.entry(symbol).or_default().push(WeightedRule {
            successor: successor.to_string(),
            weight,
        });
    }

    pub fn expand(&self, iterations: usize, rng: &mut StdRng) -> String {
        let mut current = self.axiom.clone();
        for _ in 0..iterations {
            current = self.step(&current, rng);
        }
        current
    }

    fn step(&self, input: &str, rng: &mut StdRng) -> String {
        let mut output = String::with_capacity(input.len() * 2);
        for ch in input.chars() {
            match self.rules.get(&ch) {
                Some(productions) => output.push_str(pick_rule(productions, rng)),
                None => output.push(ch),
            }
        }
        output
    }
}

fn pick_rule<'a>(rules: &'a [WeightedRule], rng: &mut StdRng) -> &'a str {
    let total: f64 = rules.iter().map(|r| r.weight).sum();
    let mut roll = rng.random::<f64>() * total;
    for rule in rules {
        roll -= rule.weight;
        if roll <= 0.0 {
            return &rule.successor;
        }
    }
    &rules.last().unwrap().successor
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    fn rng(seed: u64) -> StdRng {
        StdRng::seed_from_u64(seed)
    }

    #[test]
    fn zero_iterations_returns_axiom() {
        let sys = LSystem::new("F");
        let result = sys.expand(0, &mut rng(0));
        assert_eq!(result, "F");
    }

    #[test]
    fn deterministic_rule_expands_correctly() {
        // A → AB, B → A (algae — classic L-system example)
        let mut sys = LSystem::new("A");
        sys.add_rule('A', "AB", 1.0);
        sys.add_rule('B', "A", 1.0);

        assert_eq!(sys.expand(1, &mut rng(0)), "AB");
        assert_eq!(sys.expand(2, &mut rng(0)), "ABA");
        assert_eq!(sys.expand(3, &mut rng(0)), "ABAAB");
        assert_eq!(sys.expand(4, &mut rng(0)), "ABAABABA");
    }

    #[test]
    fn symbols_without_rules_pass_through_unchanged() {
        let mut sys = LSystem::new("FXF");
        sys.add_rule('F', "FF", 1.0);
        // X has no rule — should stay as X
        let result = sys.expand(1, &mut rng(0));
        assert_eq!(result, "FFXFF");
    }

    #[test]
    fn bracket_symbols_pass_through_unchanged() {
        let mut sys = LSystem::new("F[+F][-F]");
        sys.add_rule('F', "FF", 1.0);
        let result = sys.expand(1, &mut rng(0));
        assert_eq!(result, "FF[+FF][-FF]");
    }

    #[test]
    fn same_seed_produces_same_output_for_stochastic_rules() {
        let mut sys = LSystem::new("X");
        sys.add_rule('X', "F[+X][-X]FX", 0.5);
        sys.add_rule('X', "F[+X]FX", 0.5);

        let a = sys.expand(4, &mut rng(42));
        let b = sys.expand(4, &mut rng(42));
        assert_eq!(a, b, "same seed must produce identical output");
    }

    #[test]
    fn different_seeds_produce_different_output_for_stochastic_rules() {
        let mut sys = LSystem::new("X");
        sys.add_rule('X', "F[+X][-X]FX", 0.5);
        sys.add_rule('X', "F[+X]FX", 0.5);

        let a = sys.expand(4, &mut rng(1));
        let b = sys.expand(4, &mut rng(2));
        assert_ne!(
            a, b,
            "different seeds should (almost certainly) produce different trees"
        );
    }

    #[test]
    fn expansion_grows_string_length() {
        let mut sys = LSystem::new("F");
        sys.add_rule('F', "FF", 1.0);
        // F → FF: doubles each iteration
        assert_eq!(sys.expand(1, &mut rng(0)).len(), 2);
        assert_eq!(sys.expand(2, &mut rng(0)).len(), 4);
        assert_eq!(sys.expand(3, &mut rng(0)).len(), 8);
    }

    #[test]
    fn weighted_rules_respect_probability_distribution() {
        // Rule A always → "X" (weight 1.0), never → "Y"
        // Over many runs, should always get X with no Y
        let mut sys = LSystem::new("A");
        sys.add_rule('A', "X", 1.0);
        sys.add_rule('A', "Y", 0.0);

        for seed in 0..20 {
            let result = sys.expand(1, &mut rng(seed));
            assert_eq!(result, "X", "zero-weight rule should never be chosen");
        }
    }
}
