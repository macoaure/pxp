# PHP and PXP syntax

PXP extends PHP syntax. Existing valid PHP source must remain valid, and PXP
will add its own language constructs.

The current [`pxp.pest`](../../engine/language/syntax/pxp.pest) grammar is only a
small draft for PXP constructs. It is not a complete PHP grammar or a working
PHP compatibility layer. The parser must support PHP syntax as well as PXP
additions before it can define accepted PXP source.
