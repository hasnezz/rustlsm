use crate::memtable::{Memtable, StorageKey, StorageLocation};

#[allow(dead_code)]
pub struct BSTMemtable {
    left: Option<Box<BSTMemtable>>,
    right: Option<Box<BSTMemtable>>,
    key: Option<StorageKey>,
    value: Option<StorageLocation>,
    size: u32,
}

#[allow(dead_code)]
impl BSTMemtable {
    pub fn new() -> Self {
        Self {
            left: None,
            right: None,
            key: None,
            value: None,
            size: 0,
        }
    }

    pub fn new_with_pair(key: StorageKey, value: StorageLocation) -> Self {
        Self {
            left: None,
            right: None,
            key: Some(key),
            value: Some(value),
            size: 1,
        }
    }

    pub fn display_in_order(&self) {
        if let Some(ref left) = self.left {
            left.display_in_order();
        }
        if let (Some(key), Some(value)) = (&self.key, &self.value) {
            println!("{:?} -> {:?}", key, value);
        }
        if let Some(ref right) = self.right {
            right.display_in_order();
        }
    }
}

impl Memtable for BSTMemtable {
    fn get(&self, key: &StorageKey) -> Option<&StorageLocation> {
        if let (Some(self_key), Some(self_value)) = (&self.key, &self.value) {
            if key == self_key {
                Some(self_value)
            } else if key < self_key {
                if let Some(ref left) = self.left {
                    left.get(key)
                } else {
                    None
                }
            } else {
                if let Some(ref right) = self.right {
                    right.get(key)
                } else {
                    None
                }
            }
        } else {
            None
        }
    }

    fn set(&mut self, key: StorageKey, value: StorageLocation) {
        if self.value.is_none() {
            self.value = Some(value);
            self.size = 1;
            return;
        }

        self.size += 1;

        if key < *self.key.as_ref().unwrap() {
            if let Some(ref mut left) = self.left {
                left.set(key, value);
            } else {
                self.left = Some(Box::new(BSTMemtable::new_with_pair(key, value)));
            }
        } else {
            if let Some(ref mut right) = self.right {
                right.set(key, value);
            } else {
                self.right = Some(Box::new(BSTMemtable::new_with_pair(key, value)));
            }
        }
    }

    fn contains(&self, key: &StorageKey) -> bool {
        if self.value.is_none() {
            return false;
        }

        let selfkey = self.key.as_ref().unwrap();
        if *key == *selfkey {
            true
        } else if *key < *selfkey {
            if let Some(ref left) = self.left {
                left.contains(key)
            } else {
                false
            }
        } else {
            if let Some(ref right) = self.right {
                right.contains(key)
            } else {
                false
            }
        }
    }

    fn foreach<F>(&self, f: &mut F)
    where
        F: FnMut(&StorageKey, &StorageLocation),
    {
        if let Some(ref left) = self.left {
            left.foreach(f);
        }
        if let (Some(key), Some(value)) = (&self.key, &self.value) {
            f(key, value);
        }
        if let Some(ref right) = self.right {
            right.foreach(f);
        }
    }

    fn size(&self) -> u32 {
        return self.size;
    }

    fn clear(&mut self) {
        self.left = None;
        self.right = None;
        self.value = None;
        self.size = 0;
    }
}

/*
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bst_insert_contains() {
        let mut tree = BSTMemtable::<i32>::new();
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
        let mut tree = BSTMemtable::new();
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
*/
