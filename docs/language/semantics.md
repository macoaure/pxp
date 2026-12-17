# PHP and PXP semantics

PHP runtime behavior is the compatibility baseline. PXP-specific constructs
will have their own defined semantics and must interoperate with PHP values,
functions, and code.

PXP-specific checks and opinions must not silently change a PHP program's
behavior. The PHP compatibility boundary depends on the supported PHP version,
extensions, and runtime configuration; those requirements are not yet set.
