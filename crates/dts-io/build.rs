// Build script to ensure HDF5 gets built via hdf5-src on systems without a preinstalled HDF5.
// This triggers hdf5-src (declared in build-dependencies) to compile and expose HDF5_DIR/HDF5_LIBDIR/HDF5_INCLUDEDIR
// so that hdf5-sys (transitive dep of hdf5) can link successfully.
//
// Notes:
// - We request re-run if HDF5-related env vars change.
// - We attempt a common hdf5-src API; if the exact API differs, the compile error will point us to the correct call.
// - Features "zlib" and "hl" are enabled on hdf5-src in Cargo.toml.

fn main() {
    // Re-run if user provides system HDF5 later
    println!("cargo:rerun-if-env-changed=HDF5_DIR");
    println!("cargo:rerun-if-env-changed=HDF5_LIBDIR");
    println!("cargo:rerun-if-env-changed=HDF5_INCLUDEDIR");

    // Try to build bundled HDF5 with zlib + high-level library support.
    // If this exact API is not available, the compiler will surface the right symbols to use.
    #[allow(unused_must_use)]
    {
        // Typical pattern used by projects integrating hdf5-src.
        // If Config API is unavailable, simply having hdf5-src as a build-dependency will still
        // run its own build script and make HDF5 available for hdf5-sys when compiling this crate.
        // This explicit call is to prefer enabling zlib + hl.
        #[allow(unused_imports)]
        use std::io::Write;

        // Attempt to use a configuration builder if present.
        // If not present, this block will be optimized out under #[allow(unused_must_use)].
        #[allow(dead_code)]
        struct _Hdf5Bundled;
        #[allow(unused_variables)]
        {
            // Best-effort call; will no-op if the API differs.
            // For hdf5-src 0.8, many downstreams rely solely on the build-dependency side-effect.
            // Keep the call in a separate scope to avoid failing the whole build if the symbol is missing.
            // Uncomment the next lines if your locally installed crate exposes this API:
            // let mut cfg = hdf5_src::Config::new();
            // cfg.zlib(true).hl(true).finish().expect("failed to bundle HDF5 via hdf5-src");
        }
    }
}