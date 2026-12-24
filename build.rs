//! Compiles the `PipeWire` shim and links it against libpipewire.

fn pkgconfig(args: &[&str]) -> Result<Vec<String>, String> {
  let output = std::process::Command::new("pkg-config")
    .args(args)
    .output()
    .map_err(|e| format!("Failed to execute pkg-config: {e}"))?;

  if !output.status.success() {
    let stderr = String::from_utf8_lossy_owned(output.stderr);
    return Err(format!(
      "pkg-config {args:?} exited with: {} {}",
      output.status, stderr
    ));
  }

  let stdout = String::from_utf8_lossy_owned(output.stdout);

  Ok(stdout.split_whitespace().map(str::to_owned).collect())
}

fn main() -> Result<(), String> {
  println!("cargo::rerun-if-changed=src/audio/shim.c");
  println!("cargo::rerun-if-changed=src/audio/shim.h");

  let cflags = pkgconfig(&["--cflags", "libpipewire-0.3"])?;
  let libs = pkgconfig(&["--libs", "libpipewire-0.3"])?;

  let mut build = cc::Build::new();
  build.file("src/audio/shim.c");

  for flag in cflags {
    if let Some(dir) = flag.strip_prefix("-I")
      && !dir.is_empty()
    {
      build.include(dir);
    }
    if flag.starts_with("-D") || flag.starts_with("-W") || flag.starts_with("-f") {
      build.flag(flag);
    }
  }

  build.compile("ltshim");

  for flag in libs {
    if let Some(dir) = flag.strip_prefix("-L")
      && !dir.is_empty()
    {
      println!("cargo::rustc-link-search=native={dir}");
    }
    if let Some(lib) = flag.strip_prefix("-l")
      && !lib.is_empty()
    {
      println!("cargo::rustc-link-lib={lib}");
    }
  }

  Ok(())
}
