// An echo server with 100 clients at once, each making 100 round trips
// of 4 bytes over TCP on this machine, as clients.kav does: a goroutine
// per connection on both sides.
package main

import (
	"fmt"
	"io"
	"net"
	"sync"
)

const clients, trips = 100, 100

func echo(c net.Conn) int {
	buf := make([]byte, 64)
	n := 0
	for {
		k, err := c.Read(buf)
		if err == io.EOF || k == 0 {
			return n
		}
		if _, err := c.Write(buf[:k]); err != nil {
			return n
		}
		n++
	}
}

func main() {
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	served := make(chan int)
	go func() {
		var wg sync.WaitGroup
		var mu sync.Mutex
		total := 0
		for i := 0; i < clients; i++ {
			c, err := l.Accept()
			if err != nil {
				panic(err)
			}
			wg.Add(1)
			go func() {
				defer wg.Done()
				n := echo(c)
				mu.Lock()
				total += n
				mu.Unlock()
			}()
		}
		wg.Wait()
		served <- total
	}()
	var wg sync.WaitGroup
	backs := make([]int, clients)
	for i := 0; i < clients; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			c, err := net.Dial("tcp", l.Addr().String())
			if err != nil {
				panic(err)
			}
			buf := make([]byte, 64)
			for t := 0; t < trips; t++ {
				if _, err := c.Write([]byte("ping")); err != nil {
					panic(err)
				}
				k, err := c.Read(buf)
				if err != nil {
					panic(err)
				}
				backs[i] += k
			}
			c.Close()
		}(i)
	}
	wg.Wait()
	back := 0
	for _, b := range backs {
		back += b
	}
	fmt.Printf("%d trips, %d bytes back\n", <-served, back)
}
