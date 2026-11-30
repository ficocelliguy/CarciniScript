// wasm-bindgen ports: `use wasm_bindgen::prelude::*`, `JsCast` (`dyn_into` / `dyn_ref` /
// `unchecked_into` / `unchecked_ref` / `is_instance_of`), `Closure`, and js_sys's `Array`, `Object`,
// `Reflect`, `Function` and `JsString`.
use wasm_bindgen::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use js_sys::{Array, Function, JsString, Object, Reflect};

struct Holder {
    _cb: Closure<dyn FnMut(JsValue)>,
}

fn sum(arr: &Array) -> f64 {
    arr.iter().filter_map(|v| v.as_f64()).sum()
}

fn main_a() {
    let add = Function::new_with_args("a, b", "return a + b");
    let r = add.call2(&JsValue::NULL, &JsValue::from(2), &JsValue::from(3)).unwrap();
    println!("{:?}", r.as_f64());
    let thrower = Function::new_no_args("throw new Error('boom')");
    match thrower.call0(&JsValue::UNDEFINED) {
        Ok(_) => println!("no"),
        Err(e) => println!("caught {}", e.is_object()),
    }
    let s = JsString::from("Hello");
    println!("{} {}", s.length(), String::from(s.clone()));
    let up: String = s.to_upper_case().into();
    println!("{up}");
    let arr = Array::of3(&1.into(), &2.5.into(), &"x".into());
    println!("{} {}", sum(&arr), arr.join("-").as_string().unwrap());
    let v: JsValue = arr.clone().into();
    println!("{} {}", v.is_instance_of::<Array>(), v.is_instance_of::<Function>());
    let a2 = v.dyn_ref::<Array>().unwrap();
    println!("{}", a2.length());
    let bad = JsValue::from_str("nope").dyn_into::<Array>();
    println!("{}", bad.is_err());
    let f: Function = add.clone().unchecked_into();
    println!("{}", f.length());
    let counter = std::rc::Rc::new(std::cell::Cell::new(0));
    let c2 = counter.clone();
    let cb = Closure::wrap(Box::new(move |x: JsValue| {
        c2.set(c2.get() + x.as_f64().unwrap() as i32);
    }) as Box<dyn FnMut(JsValue)>);
    let func: &Function = cb.as_ref().unchecked_ref();
    func.call1(&JsValue::NULL, &JsValue::from(5)).unwrap();
    func.call1(&JsValue::NULL, &JsValue::from(6)).unwrap();
    println!("{}", counter.get());
    let h = Holder { _cb: cb };
    drop(h);
    let once = Closure::once_into_js(move || 42);
    let of: Function = once.dyn_into().unwrap();
    println!("{:?}", of.call0(&JsValue::NULL).unwrap().as_f64());
    let obj = Object::new();
    Reflect::set(&obj, &"k".into(), &"v".into()).unwrap();
    println!("{} {:?}", Reflect::has(&obj, &"k".into()).unwrap(), Reflect::get(&JsValue::NULL, &"k".into()).is_err());
    println!("{}", obj.has_own_property(&"k".into()));
    let ents = Object::entries(&obj);
    for e in ents.iter() {
        let pair: Array = e.dyn_into().unwrap();
        println!("{:?}={:?}", pair.get(0).as_string(), pair.get(1).as_string());
    }
    let keys = Reflect::own_keys(&obj).unwrap().to_vec();
    println!("{}", keys.len());
    let forgotten = Closure::new(move || {});
    forgotten.forget();
}


#[wasm_bindgen]
pub fn double(x: f64) -> f64 { x * 2.0 }

fn pick(v: &wasm_bindgen::JsValue) -> js_sys::Array {
    js_sys::Array::from(v)
}

fn main_b() {
    let a = pick(&JsValue::from(vec![1, 2, 3]));
    let o = js_sys::Object::new();
    js_sys::Reflect::set(&o, &JsValue::from("n"), &a).unwrap();
    println!("{} {}", a.length(), js_sys::Object::keys(&o).length());
    println!("{}", double(2.0));
    let x: JsValue = a.into();
    println!("{}", x.is_array());
}

fn main() {
    main_a();
    main_b();
}
