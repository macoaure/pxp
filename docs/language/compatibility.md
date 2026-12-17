# PHP and PXP compatibility

## Goal

PXP is an extension of PHP. Its runtime is intended to interpret PXP-specific
language features and existing PHP programs, preserving PHP behavior for PHP
code.

## Initial execution approach

PHP 8.5 is the syntax reference for the first executable slice. PXP can execute
its documented scalar statement subset with `pxp --run <file>`; numeric
expressions remain available through `pxp --eval '<expression>'`. The first
slice is an independent Rust interpreter prototype and does not claim general
PHP 8.5 compatibility. Use PHP CLI to run PHP programs that require features
outside the documented subset.

How PHP and PXP constructs will be combined in a project or source file remains
to be defined.

## Compatibility boundary

The supported PHP versions, extensions, CLI configuration, and Composer
integration still need to be specified. Full compatibility should only be
claimed against a defined support matrix and compatibility test suite.
