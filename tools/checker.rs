//! Development checks only. The platform implementation is entirely NX++.
use nexa::{
    binary, contracts, linker::Program,
    vm::{Execution, Limits, Vm},
    Language, Module, Value,
};
use nexa_compiler::compiler::{self, formatter};
use std::{env, fs, path::Path};

fn sources(folder: &Path, apply_format: bool) -> Result<Vec<String>, String> {
    let mut paths: Vec<_> = fs::read_dir(folder)
        .map_err(|e| e.to_string())?
        .map(|entry| entry.map(|e| e.path()).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    paths.retain(|p| p.extension().is_some_and(|ext| ext == "nxpp"));
    paths.sort();
    paths.into_iter().map(|path| {
        let source = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let formatted = formatter::format(&source).map_err(|e| format!("{}: {e}", path.display()))?;
        if source != formatted {
            if !apply_format {
                return Err(format!("{}: run check.py --format", path.display()));
            }
            fs::write(&path, &formatted).map_err(|e| e.to_string())?;
        }
        Ok(formatted)
    }).collect()
}

fn compile(sources: &[String]) -> Result<Module, String> {
    compiler::compile_named_for_language(
        &sources.iter().map(String::as_str).collect::<Vec<_>>(),
        false, None, &[], &contracts::Registry::default(), Language::PlusPlus,
    )
}

fn vm(bytes: &[u8], registry: &contracts::Registry, fixtures: &Path) -> Result<Vm, String> {
    let mut vm = Vm::new(Program::link_with_registry(bytes, &[], registry)?, Limits::default())?;
    vm.share_native_path("/fixture", fixtures, false, false)?;
    Ok(vm)
}

fn finish(vm: &mut Vm, mut turn: Execution) -> Result<Option<Value>, String> {
    for _ in 0..1000 {
        match turn {
            Execution::Completed(value) => return Ok(value),
            Execution::Paused => turn = vm.resume_execution()?,
            other => return Err(format!("unexpected external operation in core test: {other:?}")),
        }
    }
    Err("test exceeded instruction budget".into())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let root = Path::new(arguments.first().ok_or("project folder required")?);
    let apply_format = arguments.iter().any(|arg| arg == "--format");
    let app_sources = sources(&root.join("src"), apply_format)?;
    let app = compile(&app_sources)?;
    let app_bytes = binary::encode(&app)?;
    binary::nxbf::decode_verified(&app_bytes)?;
    let build = root.join("build");
    fs::create_dir_all(&build)?;
    let fixtures = build.join("fixtures");
    fs::create_dir_all(&fixtures)?;
    fs::write(fixtures.join("sample.nxb"), b"abc")?;
    fs::write(fixtures.join("empty.nxb"), b"")?;
    fs::write(fixtures.join("large.nxb"), vec![0u8; 100])?;
    let registry = contracts::parse(nexa::text_host::CONTRACT)?;
    // Check the actual application entry and capture its single status line.
    let mut app_vm = vm(&app_bytes, &registry, &fixtures)?;
    let main_id = app.functions.iter().find(|f| f.name == "Main").ok_or("Main missing")?.id;
    let Execution::AwaitingHost(line) = app_vm.start(main_id, &[])? else {
        return Err("Main must emit its platform status".into());
    };
    if line.function.get() != nexa::text_host::PRINT_LINE {
        return Err("unexpected host operation in Main".into());
    }
    let [Value::String(status)] = line.args.as_slice() else {
        return Err("Main status must be text".into());
    };
    println!("{status}");
    let turn = app_vm.resume(line.sequence, None)?;
    finish(&mut app_vm, turn)?;
    let mut test_sources = app_sources;
    test_sources.extend(sources(&root.join("tests"), apply_format)?);
    let suite = compile(&test_sources)?;
    let suite_bytes = binary::encode(&suite)?;
    binary::nxbf::decode_verified(&suite_bytes)?;
    let mut count = 0;
    for function in suite.functions.iter().filter(|f| f.exported && f.name.starts_with("Test_")) {
        let mut test_vm = vm(&suite_bytes, &registry, &fixtures)?;
        let turn = test_vm.start(function.id, &[]).map_err(|e| format!("{}: {e}", function.name))?;
        if finish(&mut test_vm, turn).map_err(|e| format!("{}: {e}", function.name))? != Some(Value::Bool(true)) {
            return Err(format!("{} failed", function.name).into());
        }
        println!("PASS {}", function.name);
        count += 1;
    }
    if count == 0 {
        return Err("no NX++ tests discovered".into());
    }
    fs::write(build.join("nexalith.nxb"), app_bytes)?;
    println!("{count} NX++ tests passed; verified build/nexalith.nxb written");
    Ok(())
}
