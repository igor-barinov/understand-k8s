# Introduction

The documents under `guide/` serve to document my journey in learning to teach what I've learned.

## Audience

This guide assumes you know the following:

- How to program (you're fluent in at least one non-frontend focused language)
- What k8s *generally* is (you understand the idea of an orchestrator maintaining a desired state)
- *Some* of the terms used for working with k8s (pods, control plane, etc.)

## A Note on LLMs

I'm using LLMs as an alternative to Google / Stackoverflow for learning what's required for this project.
**No code written is LLM generated**; my goal is to learn, not to make 1:1 k8s clone in Rust. 
However, I will be using LLMs to "grade" my code; that is I'll use its judgement to see how idiomatic my Rust implementation is and how correct it is.

## The Goal Feature Set

The bare-minimum tool we'd like should be able to orchestrate at least 2 pods, where a pod is a single container.
This means we need:
- A CLI
- A server to handle CLI clients
- A control plane and workers
- A database

## Chapters

Each chapter will focus one feature and learnings from implementing that feature.
Below is an index:

- [Chapter 1: The HTTP Server](./CHAPTER-1-HTTP-SERVER.md)
