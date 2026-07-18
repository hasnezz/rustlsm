use std::cmp::Ord;

pub struct BSTNode<T> {
    left: Option<Box<BSTNode<T>>>,
    right: Option<Box<BSTNode<T>>>,
    value: Option<T>,
    size: u32,
}

#[allow(dead_code)]
impl<T: Ord + std::fmt::Debug> BSTNode<T> {
    pub fn new() -> Self {
        Self {
            left: None,
            right: None,
            value: None,
            size: 0,
        }
    }

    pub fn new_with_value(value: T) -> Self {
        Self {
            left: None,
            right: None,
            value: Some(value),
            size: 1,
        }
    }

    pub fn insert(&mut self, value: T) {
        if self.value.is_none() {
            self.value = Some(value);
            self.size = 1;
            return;
        }

        self.size += 1;

        if value < *self.value.as_ref().unwrap() {
            if let Some(ref mut left) = self.left {
                left.insert(value);
            } else {
                self.left = Some(Box::new(BSTNode::new_with_value(value)));
            }
        } else {
            if let Some(ref mut right) = self.right {
                right.insert(value);
            } else {
                self.right = Some(Box::new(BSTNode::new_with_value(value)));
            }
        }
    }

    pub fn contains(&self, value: &T) -> bool {
        if self.value.is_none() {
            return false;
        }

        let selfv = self.value.as_ref().unwrap();
        if *value == *selfv {
            true
        } else if *value < *selfv {
            if let Some(ref left) = self.left {
                left.contains(value)
            } else {
                false
            }
        } else {
            if let Some(ref right) = self.right {
                right.contains(value)
            } else {
                false
            }
        }
    }

    pub fn display_in_order(&self) {
        if let Some(ref left) = self.left {
            left.display_in_order();
        }
        if let Some(ref value) = self.value {
            println!("{:?}", value);
        }
        if let Some(ref right) = self.right {
            right.display_in_order();
        }
    }

    pub fn clear(&mut self) {
        self.left = None;
        self.right = None;
        self.value = None;
        self.size = 0;
    }

    pub fn foreach<F>(&self, f: &mut F)
    where
        F: FnMut(&T),
    {
        if let Some(ref left) = self.left {
            left.foreach(f);
        }
        if let Some(ref value) = self.value {
            f(value);
        }
        if let Some(ref right) = self.right {
            right.foreach(f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bst_insert_contains() {
        let mut tree = BSTNode::<i32>::new();
        assert!(!tree.contains(&0));

        for i in 0..100 {
            tree.insert(i);
        }
        for i in 0..100 {
            assert!(tree.contains(&i));
        }
        assert!(tree.contains(&20));
        tree.clear();
        assert!(!tree.contains(&10))
    }

    #[test]
    fn test_bst_size() {
        let mut tree = BSTNode::new();
        assert_eq!(0, tree.size);
        tree.insert(10);
        assert_eq!(1, tree.size);
        tree.clear();
        assert_eq!(0, tree.size);

        for i in 0..100 {
            tree.insert(i);
        }
        assert_eq!(100, tree.size);
    }

    // #[test]
    // fn test_bst_foreach_order() {
    //     let mut tree = BSTNode::new();
    // }
}
