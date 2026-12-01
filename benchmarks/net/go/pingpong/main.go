// 10,000 round trips over TCP on this machine: a client goroutine sends
// 8 bytes, a server goroutine sends them back, as pingpong.kav does.
// Go's runtime waits on the system's queue (IOCP on Windows).
package main

import (
	"fmt"
	"io"
	"net"
)

func main() {
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	trips := make(chan int)
	go func() {
		c, err := l.Accept()
		if err != nil {
			panic(err)
		}
		buf := make([]byte, 64)
		n := 0
		for {
			k, err := c.Read(buf)
			if err == io.EOF || k == 0 {
				break
			}
			if _, err := c.Write(buf[:k]); err != nil {
				break
			}
			n++
		}
		trips <- n
	}()
	c, err := net.Dial("tcp", l.Addr().String())
	if err != nil {
		panic(err)
	}
	ping := []byte("pingpong")
	buf := make([]byte, 64)
	back := 0
	for i := 0; i < 10000; i++ {
		if _, err := c.Write(ping); err != nil {
			panic(err)
		}
		k, err := c.Read(buf)
		if err != nil {
			panic(err)
		}
		back += k
	}
	c.Close()
	fmt.Printf("%d trips, %d bytes back\n", <-trips, back)
}
