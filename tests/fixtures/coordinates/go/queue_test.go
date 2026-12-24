package queue

import "testing"

func TestHost(t *testing.T) {
	host, err := Host("amqp://guest:guest@broker:5672/")
	if err != nil || host != "broker" {
		t.Fatalf("Host() = %q, %v", host, err)
	}
}
