//! One-dimensional knapsack and subset sum.
//!
//! ```
//! use algo_lib::misc::knapsack::{subset_sum, Knapsack};
//!
//! let mut bag = Knapsack::new();
//! bag.add_once(5, 9i64);
//! bag.add_bounded(3, 5, 2);
//! bag.add_unlimited(2, 3);
//! assert_eq!(bag.solve(11)[11], Some(19));
//! assert_eq!(bag.reconstruct_at_most(11), (19, vec![1, 2, 0]));
//! assert!(subset_sum(&[2, 3, 4], 4)[4]);
//! ```

mod reachability;
mod weighted;

// The submission builder follows crate-qualified imports to load these modules.
pub use crate::misc::knapsack::reachability::{
    subset_sum, subset_sum_bounded, subset_sum_unlimited, SubsetSum,
};
pub use crate::misc::knapsack::weighted::{
    knapsack, knapsack_bounded, knapsack_unlimited, Knapsack,
};
