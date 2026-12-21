//! A growable array whose copies share memory until one of them is written to.

use std::{array, sync::Arc};

const PAGE: usize = 256;

/// Cloning copies one pointer per 256 items. The first write to a page that is
/// shared with another copy duplicates that page.
#[derive(Clone)]
pub(crate) struct Paged<T> {
    pages: Vec<Arc<[T; PAGE]>>,
    len: u32,
}

impl<T> Default for Paged<T> {
    fn default() -> Self {
        Self {
            pages: Vec::new(),
            len: 0,
        }
    }
}

impl<T: Clone + Default> Paged<T> {
    pub fn len(&self) -> u32 {
        self.len
    }

    #[inline]
    pub fn get(&self, index: u32) -> &T {
        &self.pages[index as usize / PAGE][index as usize % PAGE]
    }

    pub fn get_checked(&self, index: u32) -> Option<&T> {
        (index < self.len).then(|| self.get(index))
    }

    #[inline]
    pub fn get_mut(&mut self, index: u32) -> &mut T {
        &mut Arc::make_mut(&mut self.pages[index as usize / PAGE])[index as usize % PAGE]
    }

    pub fn push(&mut self, item: T) -> u32 {
        let index = self.len;
        if index as usize == self.pages.len() * PAGE {
            self.pages.push(Arc::new(array::from_fn(|_| T::default())));
        }
        self.len += 1;
        *self.get_mut(index) = item;
        index
    }

    pub fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?;
        Some(self.get(self.len).clone())
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let pages = self.pages.iter().flat_map(|page| page.iter());
        pages.take(self.len as usize)
    }

    /// The indices at which this may differ from an earlier copy of it.
    pub fn changed_since<'a>(&'a self, earlier: &'a Self) -> impl Iterator<Item = u32> + 'a {
        self.pages
            .iter()
            .enumerate()
            .filter(|(i, page)| {
                earlier
                    .pages
                    .get(*i)
                    .is_none_or(|old| !Arc::ptr_eq(old, page))
            })
            .flat_map(|(i, _)| (i * PAGE) as u32..((i + 1) * PAGE) as u32)
            .take_while(|&i| i < self.len)
    }
}
