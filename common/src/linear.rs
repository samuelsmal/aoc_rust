use crate::rational::Rational;
use anyhow::{Result, ensure};
use std::borrow::Borrow;
use std::collections::BTreeMap;

/// One linear equation: the sum of `coef * var` is `rhs[i]`, for each of the `N`
/// right-hand sides. Coefficients that are zero are not stored.
#[derive(Clone, Debug)]
struct Equation<K, const N: usize> {
    coefs: BTreeMap<K, Rational>,
    rhs: [Rational; N],
}

impl<K: Ord + Clone, const N: usize> Equation<K, N> {
    /// self -= f * other
    fn sub_scaled(&mut self, f: Rational, other: &Equation<K, N>) {
        for (var, &c) in &other.coefs {
            let v = self.coefs.get(var).copied().unwrap_or(Rational::ZERO) - f * c;
            if v.is_zero() {
                self.coefs.remove(var);
            } else if let Some(slot) = self.coefs.get_mut(var) {
                *slot = v;
            } else {
                self.coefs.insert(var.clone(), v);
            }
        }
        for (r, &o) in self.rhs.iter_mut().zip(&other.rhs) {
            *r = *r - f * o;
        }
    }
}

/// A system of linear equations with exact fractions, solved with Gauss-Jordan
/// elimination as each equation is added.
///
/// The variables have keys of type `K`. The system solves `N` right-hand sides at the
/// same time, with the same coefficients: for example `N = 2` for the x and y
/// coordinates of points. The system can be underdetermined: [`value`](Self::value)
/// gives only the variables that have a unique value.
#[derive(Clone, Debug)]
pub struct LinearSystem<K, const N: usize> {
    /// Each pivot equation has coefficient 1 for its pivot variable, and 0 for all
    /// other pivot variables.
    pivots: BTreeMap<K, Equation<K, N>>,
}

impl<K: Ord + Clone, const N: usize> LinearSystem<K, N> {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        LinearSystem {
            pivots: BTreeMap::new(),
        }
    }

    /// Adds the equation `sum of coef * var = rhs`. A variable can occur more than
    /// once; its coefficients are added. Returns an error if the equation contradicts
    /// the equations already added. An equation that adds no information is ignored.
    pub fn add(&mut self, coefs: impl IntoIterator<Item = (K, i64)>, rhs: [i64; N]) -> Result<()> {
        let mut eq = Equation {
            coefs: BTreeMap::new(),
            rhs: rhs.map(Rational::from),
        };
        for (var, c) in coefs {
            let v = eq.coefs.entry(var).or_insert(Rational::ZERO);
            *v = *v + Rational::from(c);
        }
        eq.coefs.retain(|_, c| !c.is_zero());

        while let Some(var) = eq
            .coefs
            .keys()
            .find(|v| self.pivots.contains_key(v))
            .cloned()
        {
            eq.sub_scaled(eq.coefs[&var], &self.pivots[&var]);
        }
        let Some((var, &f)) = eq.coefs.first_key_value() else {
            ensure!(
                eq.rhs.iter().all(|r| r.is_zero()),
                "the equation contradicts the system"
            );
            return Ok(());
        };
        let var = var.clone();
        for c in eq.coefs.values_mut() {
            *c = *c / f;
        }
        for r in &mut eq.rhs {
            *r = *r / f;
        }
        for row in self.pivots.values_mut() {
            if let Some(&g) = row.coefs.get(&var) {
                row.sub_scaled(g, &eq);
            }
        }
        self.pivots.insert(var, eq);
        Ok(())
    }

    /// The value of `var`, if the equations fix it. `var` can be a borrowed form of
    /// the key, for example a `&str` for `String` keys.
    pub fn value<B: Ord + ?Sized>(&self, var: &B) -> Option<[Rational; N]>
    where
        K: Borrow<B>,
    {
        let eq = self.pivots.get(var)?;
        (eq.coefs.len() == 1).then_some(eq.rhs)
    }

    /// All variables that the equations fix, with their values.
    pub fn values(&self) -> impl Iterator<Item = (&K, [Rational; N])> {
        self.pivots
            .iter()
            .filter(|(_, eq)| eq.coefs.len() == 1)
            .map(|(var, eq)| (var, eq.rhs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(n: i64) -> Rational {
        Rational::from(n)
    }

    #[test]
    fn solves_a_determined_system() {
        // x + y = 3, x - y = 1
        let mut sys = LinearSystem::<&str, 1>::new();
        sys.add([("x", 1), ("y", 1)], [3]).unwrap();
        sys.add([("x", 1), ("y", -1)], [1]).unwrap();
        assert_eq!(sys.value(&"x"), Some([int(2)]));
        assert_eq!(sys.value(&"y"), Some([int(1)]));
    }

    #[test]
    fn keeps_free_variables_unknown() {
        // a = 1, b - c = 2: only a is fixed.
        let mut sys = LinearSystem::<&str, 1>::new();
        sys.add([("a", 1)], [1]).unwrap();
        sys.add([("b", 1), ("c", -1)], [2]).unwrap();
        assert_eq!(sys.value(&"a"), Some([int(1)]));
        assert_eq!(sys.value(&"b"), None);
        assert_eq!(sys.value(&"c"), None);
        assert_eq!(sys.values().count(), 1);
    }

    #[test]
    fn solves_backward_and_with_fractions() {
        // m is the midpoint of a and b, m = 1, a = 0, so b = 2. Then c = b / 3.
        let mut sys = LinearSystem::<&str, 1>::new();
        sys.add([("m", 2), ("a", -1), ("b", -1)], [0]).unwrap();
        sys.add([("m", 1)], [1]).unwrap();
        sys.add([("a", 1)], [0]).unwrap();
        sys.add([("c", 3), ("b", -1)], [0]).unwrap();
        assert_eq!(sys.value(&"b"), Some([int(2)]));
        assert_eq!(sys.value(&"c"), Some([Rational::new(2, 3)]));
    }

    #[test]
    fn solves_several_right_hand_sides() {
        let mut sys = LinearSystem::<u32, 2>::new();
        sys.add([(0, 1)], [10, 20]).unwrap();
        sys.add([(1, 1), (0, -1)], [1, -1]).unwrap();
        assert_eq!(sys.value(&1), Some([int(11), int(19)]));
    }

    #[test]
    fn looks_up_a_borrowed_key() {
        let mut sys = LinearSystem::<String, 1>::new();
        sys.add([("x".to_string(), 1)], [5]).unwrap();
        assert_eq!(sys.value("x"), Some([int(5)]));
    }

    #[test]
    fn adds_repeated_variables() {
        let mut sys = LinearSystem::<&str, 1>::new();
        sys.add([("x", 1), ("x", 1)], [4]).unwrap();
        assert_eq!(sys.value(&"x"), Some([int(2)]));
    }

    #[test]
    fn accepts_a_redundant_equation() {
        let mut sys = LinearSystem::<&str, 1>::new();
        sys.add([("x", 1)], [2]).unwrap();
        sys.add([("x", 2)], [4]).unwrap();
        assert_eq!(sys.value(&"x"), Some([int(2)]));
    }

    #[test]
    fn rejects_a_contradiction() {
        let mut sys = LinearSystem::<&str, 1>::new();
        sys.add([("x", 1), ("y", 1)], [1]).unwrap();
        assert!(sys.add([("x", 2), ("y", 2)], [3]).is_err());
    }
}
