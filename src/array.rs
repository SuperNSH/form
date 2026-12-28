use std::cell::RefCell;
use std::cmp::Ordering;
use std::panic::Location;
use std::rc::Rc;

use gpui_form_core::FieldPath;
use nsh_core::prelude::*;

use crate::field::{Access, AnyField, Field, Id, Locate, Part, access, access_opt};
use crate::form::Form;
use crate::group::FieldGroup;
use crate::validation::{Event, ValidationCause};

#[derive(Clone, Default)]
pub(crate) struct Rows {
    pub(crate) keys: Vec<u64>,
    next: u64,
}

impl Rows {
    pub(crate) fn sync(&mut self, len: usize) {
        while self.keys.len() < len {
            let fresh = self.fresh();
            self.keys.push(fresh);
        }
        self.keys.truncate(len);
    }

    fn fresh(&mut self) -> u64 {
        let key = self.next;
        self.next += 1;
        key
    }
}

type Len<H> = Box<dyn Fn(&H) -> Option<usize>>;

pub(crate) struct Table<H> {
    pub(crate) rows: Rc<RefCell<Rows>>,
    pub(crate) locate: Locate,
    pub(crate) len: Len<H>,
}

#[allow(clippy::ptr_arg)]
fn vec_len<I>(items: &Vec<I>) -> usize {
    items.len()
}

fn move_index(row: usize, from: usize, to: usize) -> usize {
    if row == from {
        to
    } else if from < to && row > from && row <= to {
        row - 1
    } else if to < from && row >= to && row < from {
        row + 1
    } else {
        row
    }
}

fn row_path(array: &Locate, rows: &RefCell<Rows>, key: u64) -> Option<FieldPath> {
    let row = position(rows, key)?;
    Some(array()?.push_index(row))
}

fn position(rows: &RefCell<Rows>, key: u64) -> Option<usize> {
    rows.borrow().keys.iter().position(|own| *own == key)
}

pub struct FieldArray<H: 'static, I: 'static> {
    field: Field<H, Vec<I>>,
    table: Stored<Rc<Table<H>>>,
}

impl<H: 'static, I: 'static> Clone for FieldArray<H, I> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<H: 'static, I: 'static> Copy for FieldArray<H, I> {}

impl<H: Clone + PartialEq + 'static, I: Clone + PartialEq + 'static> FieldArray<H, I> {
    pub(crate) fn new(field: Field<H, Vec<I>>) -> Self {
        let record = field.record();
        record.shape.set(Some(vec_len::<I> as fn(&Vec<I>) -> usize));
        let get = record.access.get.clone();
        let form = field.form;
        let table = form.table(field.id(), || Table {
            rows: Rc::default(),
            locate: record.locate.clone(),
            len: Box::new(move |values: &H| get(values).map(Vec::len)),
        });
        form.bump();
        Self {
            field,
            table: form.owner.run(|| stored(table)),
        }
    }

    fn rows(&self) -> Rc<RefCell<Rows>> {
        self.table.with(|table| table.rows.clone())
    }

    pub fn len(&self) -> usize {
        self.field.track_shape();
        let len = self.field.len_with(Vec::len);
        self.rows().borrow_mut().sync(len);
        len
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn keys(&self) -> Vec<u64> {
        self.len();
        self.rows().borrow().keys.clone()
    }

    pub fn items(&self) -> Vec<I> {
        self.field.value()
    }

    #[track_caller]
    pub fn item_field(&self, index: usize) -> Field<H, I> {
        self.row_field(index, None, |item: &I| item, |item: &mut I| item)
    }

    #[track_caller]
    pub fn item_group(&self, index: usize) -> FieldGroup<H, I> {
        FieldGroup::new(self.item_field(index))
    }

    #[track_caller]
    pub fn field_of<T>(
        &self,
        index: usize,
        name: &'static str,
        get: impl Fn(&I) -> &T + 'static,
        get_mut: impl Fn(&mut I) -> &mut T + 'static,
    ) -> Field<H, T>
    where
        T: Clone + PartialEq + 'static,
    {
        self.row_field(index, Some(name), get, get_mut)
    }

    #[track_caller]
    pub fn array_of<J>(
        &self,
        index: usize,
        name: &'static str,
        get: impl Fn(&I) -> &Vec<J> + 'static,
        get_mut: impl Fn(&mut I) -> &mut Vec<J> + 'static,
    ) -> FieldArray<H, J>
    where
        J: Clone + PartialEq + 'static,
    {
        FieldArray::new(self.row_field(index, Some(name), get, get_mut))
    }

    #[track_caller]
    fn row_field<T>(
        &self,
        index: usize,
        name: Option<&'static str>,
        get: impl Fn(&I) -> &T + 'static,
        get_mut: impl Fn(&mut I) -> &mut T + 'static,
    ) -> Field<H, T>
    where
        T: Clone + PartialEq + 'static,
    {
        let site = Location::caller();
        let len = self.len();
        assert!(index < len, "row {index} is out of range for {len} rows");
        let rows = self.rows();
        let key = rows.borrow().keys[index];
        let array = self.field.record();
        let read_array = array.access.get.clone();
        let write_array = array.access.get_mut.clone();
        let read_rows = rows.clone();
        let write_rows = rows.clone();
        let row_access: Access<H, T> = access_opt(
            move |form: &H| {
                let row = position(&read_rows, key)?;
                read_array(form)?.get(row).map(&get)
            },
            move |form: &mut H| {
                let row = position(&write_rows, key)?;
                write_array(form)?.get_mut(row).map(&get_mut)
            },
        );
        let array_path = array.locate.clone();
        let locate: Locate = Rc::new(move || {
            let path = row_path(&array_path, &rows, key)?;
            Some(match name {
                Some(name) => path.push_name(name),
                None => path,
            })
        });
        let mut id = self.field.id();
        id.push(Part::Row(key));
        id.extend(name.map(Part::Name));
        self.field.form.register(site, id, row_access, locate)
    }

    fn edit(
        &self,
        remap: impl Fn(usize) -> Option<usize>,
        keys: impl FnOnce(&mut Rows),
        items: impl FnOnce(&mut Vec<I>),
        from: usize,
    ) {
        let prefix = self.field.path();
        self.field.form.remap_rows(&prefix, remap);
        keys(&mut self.rows().borrow_mut());
        self.field.write_value(items);
        self.field.form.bump();
        self.field.bump_shape();
        self.changed_at(from);
    }

    pub fn push_value(&self, value: I) {
        let before = self.len();
        self.edit(
            Some,
            |rows| {
                let key = rows.fresh();
                rows.keys.push(key);
            },
            |items| items.push(value),
            before,
        );
    }

    pub fn insert_value(&self, index: usize, value: I) {
        let index = index.min(self.len());
        self.edit(
            |row| Some(if row >= index { row + 1 } else { row }),
            |rows| {
                let key = rows.fresh();
                rows.keys.insert(index, key);
            },
            |items| items.insert(index, value),
            index,
        );
    }

    pub fn replace_value(&self, index: usize, value: I) {
        if index >= self.len() {
            return;
        }
        self.field.update_value(|items| items[index] = value);
        self.changed_at(index);
    }

    pub fn remove_value(&self, index: usize) {
        if index >= self.len() {
            return;
        }
        self.edit(
            |row| match row.cmp(&index) {
                Ordering::Equal => None,
                Ordering::Greater => Some(row - 1),
                Ordering::Less => Some(row),
            },
            |rows| {
                rows.keys.remove(index);
            },
            |items| {
                items.remove(index);
            },
            index,
        );
    }

    pub fn swap_values(&self, a: usize, b: usize) {
        let len = self.len();
        if a >= len || b >= len || a == b {
            return;
        }
        self.edit(
            |row| {
                Some(if row == a {
                    b
                } else if row == b {
                    a
                } else {
                    row
                })
            },
            |rows| rows.keys.swap(a, b),
            |items| items.swap(a, b),
            a.min(b),
        );
    }

    pub fn move_value(&self, from: usize, to: usize) {
        let len = self.len();
        if from >= len || to >= len || from == to {
            return;
        }
        self.edit(
            |row| Some(move_index(row, from, to)),
            |rows| {
                let key = rows.keys.remove(from);
                rows.keys.insert(to, key);
            },
            |items| {
                let item = items.remove(from);
                items.insert(to, item);
            },
            from.min(to),
        );
    }

    pub fn clear_values(&self) {
        self.edit(|_| None, |rows| rows.keys.clear(), |items| items.clear(), 0);
    }

    pub fn validate_from(&self, index: usize, cause: ValidationCause) {
        let mut rows = self.field.form.rows_from(&self.field.path(), index);
        rows.retain(|row| row.entry().touched);
        self.field
            .form
            .run_event(Event::of_cause(cause), &rows, true);
    }

    fn changed_at(&self, from: usize) {
        let prefix = self.field.path();
        let mut rows: Vec<Rc<dyn AnyField<H>>> = self.field.form.rows_from(&prefix, from);
        rows.retain(|row| row.entry().touched);
        self.field.changed(rows);
    }
}

impl<H: Clone + PartialEq + 'static> Form<H> {
    #[track_caller]
    pub fn array_field<I, G, M>(
        &self,
        path: &[&'static str],
        get: G,
        get_mut: M,
    ) -> FieldArray<H, I>
    where
        I: Clone + PartialEq + 'static,
        G: Fn(&H) -> &Vec<I> + 'static,
        M: Fn(&mut H) -> &mut Vec<I> + 'static,
    {
        let id: Id = path.iter().copied().map(Part::Name).collect();
        let field_path = FieldPath::new(path);
        let locate: Locate = Rc::new(move || Some(field_path.clone()));
        FieldArray::new(self.register(Location::caller(), id, access(get, get_mut), locate))
    }
}
