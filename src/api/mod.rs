mod model;

use mlua::{Function, RegistryKey, Table, prelude::*};
use model::Config;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

pub enum Action {
    Cmd(String),      // "focus_left"
    Lua(RegistryKey), // function() ... end
}

// "строка или функция" принимается прямо в сигнатуре Lua-функции
impl FromLua for Action {
    fn from_lua(v: LuaValue, lua: &Lua) -> LuaResult<Self> {
        match v {
            LuaValue::String(s) => Ok(Action::Cmd(s.to_str()?.to_string())),
            LuaValue::Function(f) => Ok(Action::Lua(lua.create_registry_value(f)?)),
            v => Err(LuaError::runtime(format!(
                "expected string or function, got {}",
                v.type_name()
            ))),
        }
    }
}

#[derive(Default)]
pub struct State {
    pub cfg: Config,
    pub keymaps: Vec<(String, String, Action)>, // (mode, key, action)
    pub hooks: HashMap<String, Vec<RegistryKey>>, // event -> callbacks
}

pub fn install(lua: &Lua, st: Rc<RefCell<State>>) -> LuaResult<()> {
    let app = lua.create_table()?;
    let merge: Function = lua.load(include_str!("prelude.lua")).eval()?;
    let raw = Rc::new(RefCell::new(lua.create_table()?)); // накопленный сырой конфиг

    // app.setup{ ... }
    let s = st.clone();
    app.set(
        "setup",
        lua.create_function(move |lua, patch: Table| {
            let merged: Table = merge.call((raw.borrow().clone(), patch))?;
            let cfg: Config = lua.from_value(LuaValue::Table(merged.clone()))?; // валидация
            *raw.borrow_mut() = merged;
            s.borrow_mut().cfg = cfg;
            Ok(())
        })?,
    )?;

    // app.map(mode, key, action)
    let s = st.clone();
    app.set(
        "map",
        lua.create_function(move |_, (mode, key, act): (String, String, Action)| {
            s.borrow_mut().keymaps.push((mode, key, act));
            Ok(())
        })?,
    )?;

    // app.on(event, fn)
    let s = st.clone();
    app.set(
        "on",
        lua.create_function(move |lua, (ev, f): (String, Function)| {
            let k = lua.create_registry_value(f)?;
            s.borrow_mut().hooks.entry(ev).or_default().push(k);
            Ok(())
        })?,
    )?;

    lua.globals().set("app", app)
}
