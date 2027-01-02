A component can keep values of its own, such as whether it's open: `<template name="fold-out" state="open: false">`.
Read one as `{{open}}` and change it in a handler, `on:activated="{{open = !open}}"`. Each one on the page has its own.
A handler can also do several things in order, with `;` between them, and front ends have `ComponentLibrary::flush`.
