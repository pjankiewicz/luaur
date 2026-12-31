use crate::records::lint_context::LintContext;
use crate::records::lint_global_local::LintGlobalLocal;

impl LintGlobalLocal {
    pub fn process(context: &mut LintContext) {
        let mut pass = LintGlobalLocal::lint_global_local();
        pass.context = context as *mut LintContext;

        for (name, global) in context.builtin_globals.iter() {
            let g = pass.globals.get_or_insert(*name);
            g.builtin = true;
            // `context.builtin_globals` owns the string and outlives this pass.
            g.deprecated = global.deprecated.as_ref().map(|s| s.as_ptr());
        }

        unsafe {
            let root = (*pass.context).root;
            luaur_ast::visit::ast_stat_visit(root, &mut pass);
        }

        pass.report();
    }
}
