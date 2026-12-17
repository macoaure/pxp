## 3. Value representation and ownership

### 3.1 Baseline layout

Target a 16-byte Value on 64-bit systems, measured using size_of and align_of; use an explicit tag and payload or an equivalent safe representation. Store null, bool, full-width i64 and IEEE f64 inline. Heap values refer to strings, arrays, objects, closures, reference cells and resources. Distinguish Undefined from Null internally. Do not assume Rust enum layout; document all valid bit patterns and initialization invariants. Do not pack pointers or use NaN boxing until profiling warrants it and integer/float semantics are proven.

Evaluate two internal heap-reference representations behind the same ownership API: direct non-null references to stable storage (with audited access) and validated indexed handles. Use generational opaque handles at FFI and weak-reference boundaries; benchmark their use in the hot path before making them universal. Include isolate identity or validate against an isolate-local table; address generation wraparound and stale handle reuse. Stable addresses and stable identities are separate invariants. A non-moving heap does not preclude moving purely internal representations with no exposed aliases.

### 3.2 Ownership operations

Define explicit operations: retain, release, move_value, borrow, ensure_unique, replace, and trace_edges. Raw bit copies of refcounted values are not ownership transfers; do not derive Copy for owning values. Define which slots own references, which borrow and which are uninitialized. Implement exception-safe frame cleanup and keep ownership accounting accurate when moving values between slots.

Keep non-atomic RC isolate-local. Check overflow/underflow; an overflow policy must not wrap. A borrow cannot outlive its owner or cross reentrant code/safepoints unless the value is pinned/rooted. Do not keep Rust references to mutable heap entries across callbacks that can reenter the engine. Expose borrow scopes and explicit temporary roots. Use explicit cleanup sequencing instead of relying solely on Rust Drop for PHP user-visible destruction.

Separate PHP reference cells (&) from shared physical array/string storage; objects preserve identity on assignment. Reference cells can alias multiple variable slots and collection entries. Strings and arrays use copy-on-write; nested references and mutation through lvalues must follow the selected PHP version. Copying a Value must not silently clone an object or break aliases. Model value categories and lvalue operations explicitly in HIR/bytecode.

### 3.3 Collections and locality

Start with ordered general arrays and packed arrays; preserve mixed integer/string keys, key coercion, insertion order, append index, tombstones, iteration behavior, and references. Add packed i64/f64 storage only after demonstrating safe fallback/materialization for mutation, references and iteration. Compare small ordered maps, hash representations and shared object property layouts. Avoid a heap allocation per scalar or per normal VM slot. Consider string inlining and interning only with bounded tables and measured benefit; PHP strings are binary strings, not necessarily UTF-8.

Objects use stable identity and metadata describing properties, visibility, initialization, magic hooks and dynamic properties. Introduce layout versions for inline caches; do not assume property access has no side effects. Keep identity separate from a reusable heap slot, and implement PHP identity observables according to the reference version.
