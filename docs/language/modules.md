# PHP and PXP modules

PHP namespace and file-loading behavior remain part of PXP's compatibility
baseline. PXP may add higher-level module features, but these must compose with
PHP code and its existing loading mechanisms.

PHP namespaces organize names, while `include` and `require` load and evaluate
files. How PXP modules map to namespaces, file loading, and Composer autoloading
is still to be designed.
