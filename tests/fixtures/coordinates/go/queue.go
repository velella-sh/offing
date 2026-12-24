package queue

import (
	"github.com/streadway/amqp"
)

// Host returns the broker host of an AMQP URL.
func Host(url string) (string, error) {
	uri, err := amqp.ParseURI(url)
	return uri.Host, err
}
