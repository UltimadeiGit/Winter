Notes on following includes.

## file
at: file
kind: overview
concepts: rule graph-model
hash: b70de7c11ab6

`#using "x.gm"` and `#include "y.grg"`, and three ways in: [[#load]] from disk, [[#parse]] from memory, [[#read]] from wherever you like. Everything ends up in *one* tree, as if it were one file. There are no modules: a rule in an included file and one in the main file share one set of names.

## load
at: 11-14
sym: pub fn load(
kind: usage
hash: 121fc28b834b

What a game calls. It gives the first mistake only. Paths in a file are relative to *that file*, not to the working directory.

## parse
at: 16-26
sym: pub fn parse(
kind: usage
hash: 1a0d5cd1c75b

Rules from strings, with made-up file names. It is the quickest way to try something in a test: `parse(&[("a.grg", "#using \"a.gm\" ..."), ("a.gm", "...")])`. [[crates/winter-graph/tests/rules.rs#file]] has examples.

## read
at: 28-51
sym: pub fn read(
kind: usage
concepts: lint
hash: e2667e5380ea
up: db7a8bf7

Gives everything that could be read *and* all mistakes. `source` supplies the text of a file, which is how the linter checks what is in the editor and not yet saved ([[crates/winter-lint/src/lib.rs#source]]).

With mistakes in the list, the tree has holes. Checking it would report names as unknown whose declarations were left out.

## loader
at: 53-107
sym: struct Loader<'a> {
kind: runtime pitfall
concepts: rule
hash: 85951fca26b4

A model is read once, however many files use it. **A rule file is not**: include it by two ways and every rule in it is "used twice". Several files that build on each other avoid it by a chain, in which each includes only the one before it. A file that includes itself, directly or round a corner, is reported.

An include is read at the place where it stands, but since names are looked up only when all is read, the order does not matter for names. It decides the order of rules, and so their numbers.
