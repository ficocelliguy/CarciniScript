//! `JsValue` beyond its methods: its functions as values (`JsValue::as_string` is the runtime's
//! `κσ.$jsv.$asString`), `JsValue::NULL` / `UNDEFINED`, and `serde_wasm_bindgen::from_value` /
//! `to_value`, which go through JSON with a schema of the static type (as `JSON::parse` does).
//! A child module of `codegen`.

use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList, HasGenericArgs},
};

use super::{Codegen, Frag};
use crate::ty::Ty;

impl Codegen<'_> {
    /// `JsValue::as_string` as a value, `JsValue::NULL`; None for other paths.
    pub(super) fn emit_jsvalue_path(&mut self, segs: &[&str]) -> Option<(Frag, Ty)> {
        let [.., owner, item] = segs else {
            return None;
        };
        let b = crate::bindings::current();
        if *owner != "JsValue" && !b.is_enum(owner) {
            return None;
        }
        match *item {
            "NULL" if *owner == "JsValue" => {
                return Some((Frag::text("null"), Ty::Extern("JsValue".into())));
            }
            "UNDEFINED" if *owner == "JsValue" => {
                return Some((Frag::text("undefined"), Ty::Extern("JsValue".into())));
            }
            _ => {}
        }
        let sig = b.types.get(*owner)?.methods.get(*item)?;
        let js = if sig.is_static {
            sig.js.clone()
        } else {
            format!("κσ.$jsv.${}", sig.js)
        };
        Some((Frag::text(js), Ty::Fn))
    }

    /// wasm-bindgen's `JsCast` (see `Checker::js_cast_method`): `v.dyn_into::<T>()` checks
    /// `v` is a `T` by its JS name (`κσ.$jsv.$dynInto(v, "Array")`), `dyn_ref` the same as an
    /// `Option`, `is_instance_of` as a `bool`; the unchecked ones are the value itself.
    pub(super) fn emit_js_cast(
        &mut self,
        m: &ast::MethodCallExpr,
        type_name: &str,
        method: &str,
        recv: &Frag,
    ) -> Option<(Frag, Ty)> {
        if !matches!(
            method,
            "dyn_into" | "dyn_ref" | "unchecked_into" | "unchecked_ref" | "is_instance_of"
        ) || !crate::bindings::is_js_type(type_name)
            || crate::bindings::current()
                .types
                .get(type_name)
                .is_some_and(|t| t.methods.contains_key(method))
        {
            return None;
        }
        let ty = self.ty_of(m.syntax()).unwrap_or(Ty::Unknown);
        let target = match (&ty, method) {
            (Ty::Result(t, _) | Ty::Option(t), "dyn_into" | "dyn_ref") => match &**t {
                Ty::Extern(n) => n.clone(),
                _ => "JsValue".to_string(),
            },
            (_, "is_instance_of") => m
                .generic_arg_list()
                .and_then(|l| l.generic_args().next())
                .map(|g| {
                    let text = g.syntax().text().to_string();
                    text.rsplit("::").next().unwrap_or(&text).trim().to_string()
                })
                .unwrap_or_else(|| "JsValue".to_string()),
            _ => return Some((recv.clone(), ty)),
        };
        let helper = match method {
            "dyn_into" => "dynInto",
            "dyn_ref" => "dynRef",
            _ => "is",
        };
        let mut f = Frag::text(format!("κσ.$jsv.${helper}("));
        f.append(recv.clone()).push(format!(", {target:?})"));
        Some((f, ty))
    }

    /// `serde_wasm_bindgen::from_value(v)` / `to_value(&x)`; None for other calls.
    pub(super) fn emit_swb_call(&mut self, c: &ast::CallExpr, segs: &[&str]) -> Option<(Frag, Ty)> {
        let f = match segs {
            ["serde_wasm_bindgen", f @ ("from_value" | "to_value")] => *f,
            [f @ ("from_value" | "to_value")]
                if crate::typeck::swb_imports(self.src).iter().any(|n| n == f) =>
            {
                *f
            }
            _ => return None,
        };
        let ty = self.raw_ty_of(c.syntax()).unwrap_or(Ty::Unknown);
        let a = c.arg_list()?.args().next()?;
        let start = self.off(c.syntax());
        let (schema_ty, head) = if f == "from_value" {
            let target = match &ty {
                Ty::Result(t, _) => (**t).clone(),
                _ => Ty::Unknown,
            };
            (target, "κσ.$swbFrom(")
        } else {
            let t = self.raw_ty_of(a.syntax()).unwrap_or(Ty::Unknown);
            (t, "κσ.$swbTo(")
        };
        let (v, _) = self.emit_expr(&a, None);
        let schema = self.json_schema_expr(&schema_ty);
        let mut out = Frag::mapped(start, head);
        out.append(v).push(format!(", {schema})"));
        Some((out, ty))
    }
}
