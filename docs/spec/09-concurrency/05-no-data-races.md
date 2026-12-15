# 9.5 No data races

Values are values (chapter 6), so a task always works on its own copy. The only way for tasks to change the same thing is `Shared<T>`, which locks automatically:

```kavach
const visits = Shared(0)
urls.parallel_map(url => {
    visits.update(n => n + 1)
    http.get(url)
})
```

A few other values are handles, not copies: a `Task`, the two ends of a channel, a `Child` (14.23), a connection (14.10). Giving one to a function or a task gives the same task, channel, program or connection, so `cancel()` on a copy of a `Task` stops the one task.

The compiler rejects code that could create a data race. There is no "remember to lock".
