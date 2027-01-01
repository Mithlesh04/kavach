# 13.4 Exactly the context needed: `kavach context`

```
kavach context orders.refund --budget 2000
```

Returns the full code of `orders.refund`, plus the outline (13.3) of everything it uses: the types it reads, the functions it calls, the capabilities it touches. It ranks what matters most and stops at the token budget. The code of `orders.refund` itself is always given whole: when it alone passes the budget, nothing else comes with it, and the last line names what was left out (`// left out to fit 200 tokens: Order, pay`). One call replaces the five to twenty file reads an assistant would otherwise make.
