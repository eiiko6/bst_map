#![cfg_attr(not(test), no_std)]

extern crate alloc;
use alloc::boxed::Box;
use core::{cmp::max, fmt};

type Branch<K, V> = Box<BSTMap<K, V>>;

/// A binary-search-tree-based map (BSTMap) data structure.
pub enum BSTMap<K, V> {
    /// Represents an empty tree.
    Empty,
    /// Represents a BSTMap node containing a key, value and optional left and right subtrees.
    Node {
        left: Branch<K, V>,
        key: K,
        value: V,
        right: Branch<K, V>,
        depth: usize,
    },
}

impl<K, V> Default for BSTMap<K, V> {
    fn default() -> Self {
        Self::Empty
    }
}

impl<K, V> BSTMap<K, V> {
    /// Creates an empty binary search tree.
    pub fn new() -> Self {
        Self::default()
    }

    /// Checks if the tree is empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use bst_map::BSTMap;
    ///
    /// let tree: BSTMap<i32, String> = BSTMap::new();
    /// assert!(tree.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }

    /// Clears the tree, removing all nodes.
    ///
    /// # Examples
    ///
    /// ```
    /// use bst_map::BSTMap;
    ///
    /// let mut tree = BSTMap::new();
    /// tree.insert(1, 1);
    /// tree.clear();
    /// assert!(tree.is_empty());
    /// ```
    pub fn clear(&mut self) {
        *self = Self::Empty
    }

    /// Returns a reference to the value of the root node, if the tree is not empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use bst_map::BSTMap;
    ///
    /// let mut tree = BSTMap::new();
    /// assert!(tree.root_val().is_none());
    /// tree.insert(10, 10);
    /// assert_eq!(tree.root_val(), Some(&10));
    /// ```
    pub fn root_val(&self) -> Option<&V> {
        match self {
            Self::Empty => None,
            Self::Node { value, .. } => Some(value),
        }
    }

    /// Counts the number of nodes in the tree.
    ///
    /// # Examples
    ///
    /// ```
    /// use bst_map::BSTMap;
    ///
    /// let mut tree = BSTMap::new();
    /// assert_eq!(tree.count_nodes(), 0);
    /// tree.insert(1, 1);
    /// tree.insert(2, 2);
    /// assert_eq!(tree.count_nodes(), 2);
    /// ```
    pub fn count_nodes(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Node { left, right, .. } => {
                let left_count = left.count_nodes();
                let right_count = right.count_nodes();
                1 + left_count + right_count
            }
        }
    }

    /// Computes the depth/height of the tree, including the root node.
    ///
    /// # Examples
    ///
    /// ```
    /// use bst_map::BSTMap;
    ///
    /// let mut tree = BSTMap::new();
    /// assert_eq!(tree.depth(), 0);
    /// tree.insert(1, 1);
    /// assert_eq!(tree.depth(), 1);
    /// tree.insert(2, 2);
    /// assert_eq!(tree.depth(), 2);
    /// ```
    pub fn depth(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Node { depth, .. } => *depth,
            // Self::Node { left, right, .. } => 1 + core::cmp::max(left.depth(), right.depth()),
        }
    }

    // /// Inserts a key into the tree without balancing.
    // ///
    // /// If the key already exists, it will not be inserted again.
    // fn insert_unbalanced(&mut self, val: K) -> &mut Self
    // where
    //     K: PartialEq + Ord,
    // {
    //     match self {
    //         Self::Empty => {
    //             *self = Self::Node {
    //                 left: Box::new(Self::Empty),
    //                 key: val,
    //                 right: Box::new(Self::Empty),
    //             };
    //             return self;
    //         }
    //         Self::Node { left, key, right } => {
    //             if *key == val {
    //                 return self;
    //             }
    //             if val < *key {
    //                 left.insert_unbalanced(val);
    //                 return self;
    //             } else {
    //                 right.insert_unbalanced(val);
    //                 return self;
    //             }
    //         }
    //     }
    // }

    /// Searches for a key in the tree.
    ///
    /// Returns a reference to the found value, or [`None`] if it doesn't exist.
    ///
    /// # Examples
    ///
    /// ```
    /// use bst_map::BSTMap;
    ///
    /// let mut tree = BSTMap::new();
    /// tree.insert(5, 5);
    /// tree.insert(3, 3);
    /// assert_eq!(tree.find(&3), Some(&3));
    /// assert!(tree.find(&999).is_none());
    /// ```
    pub fn find(&self, key: &K) -> Option<&V>
    where
        K: PartialEq + Ord,
    {
        match self {
            Self::Empty => None,
            Self::Node {
                left,
                key: k,
                value,
                right,
                ..
            } => {
                if k == key {
                    return Some(&value);
                } else if key < k {
                    return left.find(key);
                } else {
                    right.find(key)
                }
            }
        }
    }

    /// Checks if a key exists in the tree.
    ///
    /// # Examples
    ///
    /// ```
    /// use bst_map::BSTMap;
    ///
    /// let mut tree = BSTMap::new();
    /// tree.insert(5, 5);
    /// assert!(tree.contains(&5));
    /// assert!(!tree.contains(&10));
    /// ```
    pub fn contains(&self, key: &K) -> bool
    where
        K: PartialEq + Ord,
    {
        self.find(key).is_some()
    }

    /// Helper function to get a reference to the left subtree of a node
    #[cfg(test)]
    fn left(&self) -> Option<&Self> {
        match self {
            Self::Node { left, .. } if !left.is_empty() => Some(left),
            _ => None,
        }
    }

    /// Helper function to get a reference to the right subtree of a node
    #[cfg(test)]
    fn right(&self) -> Option<&Self> {
        match self {
            Self::Node { right, .. } if !right.is_empty() => Some(right),
            _ => None,
        }
    }

    /// Helper function to get a reference to the node at the left end of the tree.
    #[cfg(test)]
    fn left_end(&self) -> Option<&Self> {
        match self {
            BSTMap::Node { left, .. } if !left.is_empty() => left.left_end(),
            BSTMap::Node { .. } => Some(self),
            BSTMap::Empty => None,
        }
    }

    /// Helper function to get a reference to the node at the right end of the tree.
    #[cfg(test)]
    fn right_end(&self) -> Option<&Self> {
        match self {
            BSTMap::Node { right, .. } if !right.is_empty() => right.right_end(),
            BSTMap::Node { .. } => Some(self),
            BSTMap::Empty => None,
        }
    }

    /// Helper function to get the balance factor of the tree.
    ///
    /// This is effectively `depth(left) - depth(right)`.
    pub fn balance_factor(&self) -> isize {
        match self {
            Self::Empty => 0,
            Self::Node { left, right, .. } => {
                let left_depth = left.depth();
                let right_depth = right.depth();
                left_depth as isize - right_depth as isize
            }
        }
    }

    /// Helper to update the height of the current node based on its children.
    fn update_depth(&mut self) {
        if let Self::Node {
            left, right, depth, ..
        } = self
        {
            *depth = 1 + max(left.depth(), right.depth());
        }
    }

    /// Helper function to rotate the tree left.
    fn rotate_left(&mut self) {
        let (key, value, depth, left, right) = match core::mem::take(self) {
            Self::Node {
                key,
                depth,
                value,
                left,
                right,
            } => (key, value, depth, left, right),
            other => {
                *self = other;
                return;
            }
        };

        match *right {
            Self::Node {
                key: r_key,
                value: r_value,
                left: r_left,
                right: r_right,
                ..
            } => {
                let mut new_left = Self::Node {
                    key,
                    value,
                    left,
                    right: r_left,
                    depth,
                };
                new_left.update_depth();

                *self = Self::Node {
                    key: r_key,
                    value: r_value,
                    left: Box::new(new_left),
                    right: r_right,
                    depth: 0, // Temporary
                };
                self.update_depth();
            }
            Self::Empty => {
                // Cannot rotate, put back
                *self = Self::Node {
                    key,
                    value,
                    left,
                    right,
                    depth,
                };
            }
        }
    }

    /// Helper function to rotate the tree right.
    fn rotate_right(&mut self) {
        let (key, value, depth, right, left) = match core::mem::take(self) {
            Self::Node {
                key,
                value,
                depth,
                left,
                right,
            } => (key, value, depth, right, left),
            other => {
                *self = other;
                return;
            }
        };

        match *left {
            Self::Node {
                key: l_key,
                value: l_value,
                left: l_left,
                right: l_right,
                ..
            } => {
                let mut new_right = Self::Node {
                    key,
                    value,
                    left: l_right,
                    right,
                    depth,
                };
                new_right.update_depth();

                *self = Self::Node {
                    key: l_key,
                    value: l_value,
                    left: l_left,
                    right: Box::new(new_right),
                    depth: 0, // Temporary
                };
                self.update_depth();
            }
            Self::Empty => {
                // Cannot rotate, put back
                *self = Self::Node {
                    key,
                    value,
                    left,
                    right,
                    depth,
                };
            }
        }
    }

    /// Helper function to rotate the left subtree left, and then the whole tree right.
    fn rotate_left_right(&mut self) {
        match self {
            Self::Empty => return,
            Self::Node { left, .. } => {
                if !left.is_empty() {
                    left.rotate_left();
                    self.rotate_right();
                }
            }
        }
    }

    /// Helper function to rotate the left subtree right, and then the whole tree left.
    fn rotate_right_left(&mut self) {
        match self {
            Self::Empty => return,
            Self::Node { right, .. } => {
                if !right.is_empty() {
                    right.rotate_right();
                    self.rotate_left();
                }
            }
        }
    }

    /// Rebalances the whole tree after it has a `abs(balance_factor)` of 1 or more.
    fn rebalance(&mut self) {
        loop {
            let bf = self.balance_factor();

            match self {
                Self::Empty => return,
                Self::Node { left, right, .. } => {
                    if bf > 1 {
                        if !left.is_empty() {
                            if left.balance_factor() >= 0 {
                                self.rotate_right();
                            } else {
                                self.rotate_left_right();
                            }
                        }
                    } else if bf < -1 {
                        if !right.is_empty() {
                            if right.balance_factor() <= 0 {
                                self.rotate_left();
                            } else {
                                self.rotate_right_left();
                            }
                        }
                    } else {
                        break;
                    }
                }
            }
        }
    }

    /// Inserts a key into the tree, rebalancing it right away.
    ///
    /// If the key already exists, it will not be inserted again.
    ///
    /// TODO: replace value instead of ignoring on duplicate
    ///
    /// # Examples
    ///
    /// ```
    /// use bst_map::BSTMap;
    ///
    /// let mut tree = BSTMap::new();
    /// tree.insert(5, 5);
    /// tree.insert(3, 3);
    /// tree.insert(7, 7);
    /// assert!(tree.contains(&5));
    /// assert!(tree.contains(&3));
    /// assert!(tree.contains(&7));
    /// ```
    pub fn insert(&mut self, key: K, val: V)
    where
        K: Ord,
    {
        match self {
            Self::Empty => {
                *self = Self::Node {
                    left: Box::new(Self::Empty),
                    key: key,
                    value: val,
                    right: Box::new(Self::Empty),
                    depth: 1,
                };
            }
            Self::Node {
                left,
                key: k,
                right,
                ..
            } => {
                if *k == key {
                    return;
                }
                if key < *k {
                    left.insert(key, val);
                    self.update_depth();
                    self.rebalance();
                    return;
                } else {
                    right.insert(key, val);
                    self.update_depth();
                    self.rebalance();
                    return;
                }
            }
        }

        self.update_depth();
        self.rebalance();
    }

    /// Helper function to take ownership of the largest key and value in the tree.
    ///
    /// Returns the Key and Value of the right-most node, and replaces that node
    /// with its left child.
    fn take_max(&mut self) -> Option<(K, V)> {
        match self {
            Self::Empty => None,
            Self::Node { right, .. } if !right.is_empty() => {
                let pair = right.take_max();
                self.update_depth();
                self.rebalance();
                pair
            }
            // This node is the max
            Self::Node { .. } => {
                let old_self = core::mem::take(self);
                if let Self::Node {
                    key, value, left, ..
                } = old_self
                {
                    // Replace this node with its left child
                    *self = *left;
                    Some((key, value))
                } else {
                    unreachable!()
                }
            }
        }
    }

    /// Remove a key from the tree.
    ///
    /// # Examples
    ///
    /// ```
    /// use bst_map::BSTMap;
    ///
    /// let mut tree = BSTMap::new();
    /// tree.insert(5, 5);
    /// tree.insert(3, 5);
    /// tree.insert(7, 7);
    /// tree.remove(&5);
    /// assert!(!tree.contains(&5));
    /// tree.remove(&7);
    /// assert!(!tree.contains(&7));
    /// tree.remove(&3);
    /// assert!(!tree.contains(&3));
    /// ```
    pub fn remove(&mut self, key: &K)
    where
        K: Ord,
    {
        match self {
            Self::Empty => return,
            Self::Node {
                left,
                key: k,
                value,
                right,
                ..
            } => {
                if *key < *k {
                    left.remove(key);
                } else if *key > *k {
                    right.remove(key);
                } else {
                    if left.is_empty() {
                        *self = *core::mem::take(right);
                    } else if right.is_empty() {
                        *self = *core::mem::take(left);
                    } else {
                        if let Some((m_k, m_val)) = left.take_max() {
                            *k = m_k;
                            *value = m_val;
                        }
                    }
                }
            }
        }
        self.update_depth();
        self.rebalance();
    }
}

impl<K, V> Clone for BSTMap<K, V>
where
    K: Clone,
    V: Clone,
{
    fn clone(&self) -> Self {
        match self {
            Self::Empty => Self::Empty,
            Self::Node {
                left,
                key,
                value,
                right,
                depth,
            } => Self::Node {
                left: left.clone(),
                key: key.clone(),
                value: value.clone(),
                right: right.clone(),
                depth: *depth,
            },
        }
    }
}

impl<K, V> PartialEq for BSTMap<K, V>
where
    K: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Empty, Self::Empty) => true,
            (
                Self::Node {
                    left: l1,
                    key: v1,
                    right: r1,
                    ..
                },
                Self::Node {
                    left: l2,
                    key: v2,
                    right: r2,
                    ..
                },
            ) => v1 == v2 && l1 == l2 && r1 == r2,
            _ => false,
        }
    }
}

impl<K, V> fmt::Debug for BSTMap<K, V>
where
    K: fmt::Debug,
    V: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fn fmt_node<K: fmt::Debug, V: fmt::Debug>(
            node: &BSTMap<K, V>,
            f: &mut fmt::Formatter,
            depth: usize,
        ) -> fmt::Result {
            match node {
                BSTMap::Empty => Ok(()),
                BSTMap::Node {
                    left,
                    key,
                    value,
                    right,
                    depth: node_depth,
                } => {
                    fmt_node(right, f, node_depth + 1)?;

                    for _ in 0..depth {
                        write!(f, "---")?;
                    }

                    writeln!(f, "{:?} [{:?}] (d:{})", key, value, node_depth)?;

                    fmt_node(left, f, node_depth + 1)?;
                    Ok(())
                }
            }
        }

        writeln!(f)?;
        fmt_node(self, f, 0)
    }
}

#[cfg(test)]
mod tests;
