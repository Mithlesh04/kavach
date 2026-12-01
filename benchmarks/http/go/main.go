// Go's net/http with the route of ../kavach/bare.kav: `GET /json` answers
// a small JSON body, encoded for each request.
// Run with ADDR=127.0.0.1:18081
package main

import (
	"encoding/json"
	"net/http"
	"os"
)

func main() {
	addr := os.Getenv("ADDR")
	if addr == "" {
		addr = "127.0.0.1:18081"
	}
	http.HandleFunc("/json", func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("content-type", "application/json")
		json.NewEncoder(w).Encode(map[string]string{"message": "Hello, World!"})
	})
	if err := http.ListenAndServe(addr, nil); err != nil {
		panic(err)
	}
}
