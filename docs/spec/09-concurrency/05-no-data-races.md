# 9.5 No data races

Values are values (chapter 6), so a task always works on its own copy. The only way for tasks to change the same thing is `Shared<T>`, which locks automatically:

```kavach
const visits = Shared(0)
urls.parallel_map(url => {
    visits.update(n => n + 1)
    http.get(url)
})
```

The compiler rejects code that could create a data race. There is no "remember to lock".
