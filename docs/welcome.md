# Welcome to Mycel

Mycel is a semantic markup language designed for power, clarity, and safety. It helps you create documents that are not just for presentation, but are part of an interconnected knowledge graph. This guide will walk you through the core concepts of the Mycel language from the bottom up.

---

## Part 1: The Basics - Writing Content

At its heart, Mycel is a simple and readable way to write structured text. If you know Markdown, you'll feel right at home.

### Text, Headings, and Paragraphs

You can write paragraphs just like you normally would. To create headings and structure your document, use the `#` symbol.

```mycel
# This is a Level 1 Heading

This is a regular paragraph of text.

## This is a Level 2 Heading

Mycel supports up to six heading levels.
```

### Inline Formatting & Links

You can add emphasis to your text with familiar syntax:

-   `*strong text*` for **strong importance**
-   `_emphasized text_` for *emphasis*
-   `~strikethrough~` for ~~strikethrough~~
-   `` `inline code` `` for `inline code`

Creating links to other documents or websites is straightforward:

```mycel
[Visit the Mycel website](https://mycel-lang.org)
[Read our contribution guide](./CONTRIBUTING.md)
```

### Lists

Mycel supports unordered, ordered, and task lists.

```mycel
- An item in an unordered list.
- Another item.

1. First item in an ordered list.
2. Second item.

- [x] A completed task.
- [ ] An incomplete task.
```

---

## Part 2: Bringing in Data

This is where Mycel starts to become more powerful than traditional markup. Mycel has a system for defining and using data directly within your documents.

### Frontmatter: Your Document's Metadata

Every `.mycel` file can start with a **frontmatter** block, written in `.mon` format. This block holds metadata about the document itself.

```mycel
--{
    title: "My First Document",
    author: "Alex",
    tags: ["getting-started", "tutorial"]
}--
```

### Directives: Using Your Data

Directives are special commands, prefixed with `@`, that allow you to work with data. They are the key to making your documents dynamic.

First, load your document's frontmatter into a variable using the `@:meta` directive:

```mycel
@:meta meta
```

Now, you can use the `@use` directive to render that data directly into your document:

```mycel
--{
    title: "My First Document"
}--
@:meta meta

# @use(meta.title)

This document is about Mycel.
```

This will render as:

```html
<h1>My First Document</h1>
<p>This document is about Mycel.</p>
```

You can also define your own variables with `@:let`:

```mycel
@:let name = "World"

Hello, @use(name)!
```

---

## Part 3: Working with External Data (`.mon`)

Keeping large amounts of data inside your `.mycel` files can get messy. Mycel's native data format, `.mon`, is the perfect solution.

Imagine you have a file named `user.mon`:

```mon
// test_files/mon/user.mon
{
    name: "Dr. Vance",
    role: "Lead Scientist"
}
```

You can import this data into your document using the `@:import` directive:

```mycel
@:import user_data from "./test_files/mon/user.mon"

## User Profile

- **Name:** @use(user_data.name)
- **Role:** @use(user_data.role)
```

This cleanly separates your data from your presentation.

---

## Part 4: Logic and Components

### Iterating with `@map`

What if your data file contains a list? The `@map` directive lets you iterate over an array and render a block of content for each item.

Given a `users.mon` file:
```mon
// A list of users
[
    { name: "Alice" },
    { name: "Bob" },
    { name: "Charlie" },
]
```

You can create a list of them in Mycel:

```mycel
@:import users from "users.mon"

### User List

@map(users)
- Welcome, @use(item.name)!
```

Inside the `@map` block, the special variables `item` and `index` are available.

### Structuring Content with Components

Components are reusable, named blocks for creating structured content like callouts, warnings, or info boxes. They use a `:::` fence.

```mycel
::: note
: title = "Important Information"
---
This is a special note. The theme can render this with a distinct style, like a blue box.
:::
```

---

## Part 5: The Knowledge Graph - Querying

Mycel's most powerful feature is its ability to index your entire project and create a queryable knowledge graph. The Mycel Query Language (MQL) lets you find and display information from across all your documents.

The `@query` directive finds documents based on their metadata or content.

For example, to find all documents with the tag `project-alpha`:

```mycel
### All Documents for Project Alpha

@query("tag:project-alpha")
- [@use(result.title)](@use(result.path))
```

Inside the `@query` block, the `result` variable holds the data for each matching document, such as its `title`, `path`, and `meta` (frontmatter).

---

## Next Steps

This guide has only scratched the surface. To learn more, please explore the following resources:

-   **[MON Cookbook](./mon_cookbook.md)**: A deep dive into the `.mon` data format and its library.
-   **Formal Specification**: For a rigorous definition of the language and its features. (Coming soon!)
