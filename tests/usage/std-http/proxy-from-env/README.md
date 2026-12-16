# std.http.proxy_from_env

`http.proxy_from_env() -> Proxy` gives the proxies the environment names: `http_proxy`, `https_proxy` and `no_proxy`, each also in capitals when the small one isn't set, `no_proxy` split at commas. While the program serves a CGI request, `HTTP_PROXY` in capitals is not read. It needs `Env`, and nothing reads these variables unless the program calls it ([spec 14.11.11](../../../../docs/spec/14-standard-library/11-http/11-around-a-request.md)). Every case sets the variables it reads, and none goes through a proxy.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-three-variables](basic-read-the-three-variables.kav) | basic | positive | The three variables in small letters |
| [forms-named-by-use](forms-named-by-use.kav) | forms | positive | Named by `use` |
| [types-a-proxy](types-a-proxy.kav) | types | positive | The fields held in variables with their types written |
| [nest-as-an-argument](nest-as-an-argument.kav) | nest | positive | Inside `new_client`, with the test server's host in `no_proxy` |
| [chain-to-the-hosts-in-order](chain-to-the-hosts-in-order.kav) | chain | positive | `skip` sorted and joined |
| [places-a-function-that-says-uses-env](places-a-function-that-says-uses-env.kav) | places | positive | In a `pub fn` with `uses Env` |
| [mix-a-host-added-with-with](mix-a-host-added-with-with.kav) | mix | positive | `skip` made longer with `with`, the result matched |
| [edges-names-in-capitals](edges-names-in-capitals.kav) | edges | positive | `HTTP_PROXY`, `HTTPS_PROXY` and `NO_PROXY` |
| [edges-small-letters-win](edges-small-letters-win.kav) | edges | positive | Both names set: the small one |
| [edges-a-cgi-request-sets-no-proxy](edges-a-cgi-request-sets-no-proxy.kav) | edges | positive | `HTTP_PROXY` left out under CGI |
| [misuse-used-as-text](misuse-used-as-text.kav) | misuse | negative | The `Proxy` kept where a `String` goes |
| [recipes-say-which-proxy-is-used](recipes-say-which-proxy-is-used.kav) | recipes | positive | Each proxy without its password, and the hosts skipped |
| [stages-a-test-needs-env](stages-a-test-needs-env.kav) | stages | negative | A test without `uses Env`, refused at check |
| n/a | inputs | | it takes nothing: what it reads is the environment, each case with its own `Env:` |
| n/a | fails | | it can't fail: a variable that isn't set is no proxy |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
