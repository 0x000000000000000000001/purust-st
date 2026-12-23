use std::rc::Rc;

pub struct PurustSTRef(perceus_ptr::CellLock<crate::UnknownType>);

impl PurustSTRef {
    #[inline(always)]
    pub fn lock(&self) -> perceus_ptr::CellLockGuard<'_, crate::UnknownType> {
        self.0.lock()
    }
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_unwrap_cell(reference: &crate::UnknownType) -> Rc<PurustSTRef> {
    reference.unwrap_class_shared::<PurustSTRef>()
}

fn purust_st_action(action: impl Fn() -> crate::UnknownType + 'static) -> crate::UnknownType {
    crate::Value::Func1(purust_core::Func1::Shared(Rc::new(move |_| action())))
}

pub fn Control_Monad_ST_Internal_run(action: crate::UnknownType) -> crate::UnknownType {
    action.unwrap_func1()(crate::Value::Unit)
}

pub fn Control_Monad_ST_Internal_pure_(value: crate::UnknownType) -> crate::UnknownType {
    purust_st_action(move || value.clone())
}

pub fn Control_Monad_ST_Internal_map_(
    map: purust_core::Func1<crate::UnknownType, crate::UnknownType>,
    action: crate::UnknownType,
) -> crate::UnknownType {
    purust_st_action(move || map(Control_Monad_ST_Internal_run(action.clone())))
}

pub fn Control_Monad_ST_Internal_bind_(
    action: crate::UnknownType,
    next: purust_core::Func1<crate::UnknownType, crate::UnknownType>,
) -> crate::UnknownType {
    purust_st_action(move || {
        let value = Control_Monad_ST_Internal_run(action.clone());
        Control_Monad_ST_Internal_run(next(value))
    })
}

pub fn Control_Monad_ST_Internal_while(
    condition: crate::UnknownType,
    body: crate::UnknownType,
) -> crate::UnknownType {
    purust_st_action(move || {
        let cond_fn = condition.unwrap_func1();
        let body_fn = body.unwrap_func1();
        while cond_fn(crate::Value::Unit).unwrap_bool() {
            body_fn(crate::Value::Unit);
        }
        crate::Value::Unit
    })
}

pub fn Control_Monad_ST_Internal_for(
    lo: i64,
    hi: i64,
    body: purust_core::Func1<i64, crate::UnknownType>,
) -> crate::UnknownType {
    purust_st_action(move || {
        for index in lo..hi {
            Control_Monad_ST_Internal_run(body(index));
        }
        crate::Value::Unit
    })
}

pub fn Control_Monad_ST_Internal_foreach(
    values: crate::UnknownType,
    body: purust_core::Func1<crate::UnknownType, crate::UnknownType>,
) -> crate::UnknownType {
    purust_st_action(move || {
        for value in values.unwrap_array().iter() {
            Control_Monad_ST_Internal_run(body(value.clone()));
        }
        crate::Value::Unit
    })
}

#[inline]
pub fn Control_Monad_ST_Internal_new_now(value: crate::UnknownType) -> crate::UnknownType {
    crate::Value::FastClass(purust_core::PurustShared::from_rc(Rc::new(PurustSTRef(perceus_ptr::CellLock::new(value)))))
}

pub fn Control_Monad_ST_Internal_new(value: crate::UnknownType) -> crate::UnknownType {
    purust_st_action(move || Control_Monad_ST_Internal_new_now(value.clone()))
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_read_cell_now(cell: &PurustSTRef) -> crate::UnknownType {
    cell.lock().clone()
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_read_ref_now(reference: &crate::UnknownType) -> crate::UnknownType {
    reference.unwrap_class::<PurustSTRef>().lock().clone()
}

#[inline]
pub fn Control_Monad_ST_Internal_read_now(reference: crate::UnknownType) -> crate::UnknownType {
    Control_Monad_ST_Internal_read_ref_now(&reference)
}

pub fn Control_Monad_ST_Internal_read(reference: crate::UnknownType) -> crate::UnknownType {
    purust_st_action(move || Control_Monad_ST_Internal_read_now(reference.clone()))
}

#[inline]
pub fn Control_Monad_ST_Internal_modifyImpl_now(
    update: purust_core::Func1<crate::UnknownType, crate::UnknownType>,
    reference: crate::UnknownType,
) -> crate::UnknownType {
    let cell = reference.unwrap_class::<PurustSTRef>();
    // Read, pure callback and write form one modification, also in Arc mode.
    let mut guard = cell.lock();
    let cur = std::mem::replace(&mut *guard, crate::Value::Unit);
    let result = update(cur);
    let state = result.get_state();
    let value = result.get_value();
    *guard = state;
    value
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modifyImpl_cell_inline<F: FnOnce(crate::UnknownType) -> crate::UnknownType>(
    update: F,
    cell: &PurustSTRef,
) -> crate::UnknownType {
    let mut guard = cell.lock();
    let cur = std::mem::replace(&mut *guard, crate::Value::Unit);
    let result = update(cur);
    let state = result.get_state();
    let value = result.get_value();
    *guard = state;
    value
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modifyImpl_ref_inline<F: FnOnce(crate::UnknownType) -> crate::UnknownType>(
    update: F,
    reference: &crate::UnknownType,
) -> crate::UnknownType {
    Control_Monad_ST_Internal_modifyImpl_cell_inline(update, &reference.unwrap_class::<PurustSTRef>())
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modifyImpl_inline<F: FnOnce(crate::UnknownType) -> crate::UnknownType>(
    update: F,
    reference: crate::UnknownType,
) -> crate::UnknownType {
    Control_Monad_ST_Internal_modifyImpl_ref_inline(update, &reference)
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modifyImpl_cell_sv<F: FnOnce(crate::UnknownType) -> (crate::UnknownType, crate::UnknownType)>(
    update: F,
    cell: &PurustSTRef,
) -> crate::UnknownType {
    let mut guard = cell.lock();
    let cur = std::mem::replace(&mut *guard, crate::Value::Unit);
    let (state, value) = update(cur);
    *guard = state;
    value
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modifyImpl_ref_sv<F: FnOnce(crate::UnknownType) -> (crate::UnknownType, crate::UnknownType)>(
    update: F,
    reference: &crate::UnknownType,
) -> crate::UnknownType {
    Control_Monad_ST_Internal_modifyImpl_cell_sv(update, &reference.unwrap_class::<PurustSTRef>())
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modifyImpl_sv<F: FnOnce(crate::UnknownType) -> (crate::UnknownType, crate::UnknownType)>(
    update: F,
    reference: crate::UnknownType,
) -> crate::UnknownType {
    Control_Monad_ST_Internal_modifyImpl_ref_sv(update, &reference)
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modify_cell_inline<F: FnOnce(crate::UnknownType) -> crate::UnknownType>(
    update: F,
    cell: &PurustSTRef,
) -> crate::UnknownType {
    let mut guard = cell.lock();
    let cur = std::mem::replace(&mut *guard, crate::Value::Unit);
    let next = update(cur);
    *guard = next.clone();
    next
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modify_ref_inline<F: FnOnce(crate::UnknownType) -> crate::UnknownType>(
    update: F,
    reference: &crate::UnknownType,
) -> crate::UnknownType {
    Control_Monad_ST_Internal_modify_cell_inline(update, &reference.unwrap_class::<PurustSTRef>())
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modify_inline<F: FnOnce(crate::UnknownType) -> crate::UnknownType>(
    update: F,
    reference: crate::UnknownType,
) -> crate::UnknownType {
    Control_Monad_ST_Internal_modify_ref_inline(update, &reference)
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modify__cell_inline<F: FnOnce(crate::UnknownType) -> crate::UnknownType>(
    update: F,
    cell: &PurustSTRef,
) -> crate::UnknownType {
    let mut guard = cell.lock();
    let cur = std::mem::replace(&mut *guard, crate::Value::Unit);
    *guard = update(cur);
    crate::Value::Unit
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modify__ref_inline<F: FnOnce(crate::UnknownType) -> crate::UnknownType>(
    update: F,
    reference: &crate::UnknownType,
) -> crate::UnknownType {
    Control_Monad_ST_Internal_modify__cell_inline(update, &reference.unwrap_class::<PurustSTRef>())
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_modify__inline<F: FnOnce(crate::UnknownType) -> crate::UnknownType>(
    update: F,
    reference: crate::UnknownType,
) -> crate::UnknownType {
    Control_Monad_ST_Internal_modify__ref_inline(update, &reference)
}

pub fn Control_Monad_ST_Internal_modifyImpl(
    update: purust_core::Func1<crate::UnknownType, crate::UnknownType>,
    reference: crate::UnknownType,
) -> crate::UnknownType {
    purust_st_action(move || Control_Monad_ST_Internal_modifyImpl_now(update.clone(), reference.clone()))
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_write_cell_now(
    value: crate::UnknownType,
    cell: &PurustSTRef,
) -> crate::UnknownType {
    *cell.lock() = value.clone();
    value
}

#[inline(always)]
pub fn Control_Monad_ST_Internal_write_ref_now(
    value: crate::UnknownType,
    reference: &crate::UnknownType,
) -> crate::UnknownType {
    Control_Monad_ST_Internal_write_cell_now(value, &reference.unwrap_class::<PurustSTRef>())
}

#[inline]
pub fn Control_Monad_ST_Internal_write_now(
    value: crate::UnknownType,
    reference: crate::UnknownType,
) -> crate::UnknownType {
    Control_Monad_ST_Internal_write_ref_now(value, &reference)
}

pub fn Control_Monad_ST_Internal_write(
    value: crate::UnknownType,
    reference: crate::UnknownType,
) -> crate::UnknownType {
    purust_st_action(move || Control_Monad_ST_Internal_write_now(value.clone(), reference.clone()))
}
