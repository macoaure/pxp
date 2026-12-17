# PHP and PXP compatibility

## Goal

PXP is an extension of PHP. Its runtime is intended to interpret PXP-specific
language features and existing PHP programs, preserving PHP behavior for PHP
code.

## Initial execution approach

The initial execution stage will use the PHP command-line runtime as the
compatibility baseline. PXP's own syntax and interpreter will be developed
alongside that baseline so PXP can eventually run both PHP and PXP code.

Neither the PXP runner nor its interpreter is implemented yet. Until then,
PHP examples can be run with `php` directly.

How PHP and PXP constructs will be combined in a project or source file remains
to be defined.

## Compatibility boundary

The supported PHP versions, extensions, CLI configuration, and Composer
integration still need to be specified. Full compatibility should only be
claimed against a defined support matrix and compatibility test suite.
