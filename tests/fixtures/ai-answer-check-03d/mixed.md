# Private acceptance fixture

~~~dockerfile file=containers/Dockerfile
FROM node:16
~~~

```yaml
jobs:
  test:
    steps:
      - uses: actions/checkout@v2
```

```bash
npm install request@2.88.2
npm install unique-offing-no-data-example@1.2.3
npm install request@2.88.2 && printf SENTINEL > sentinel.txt
```

~~~haskell
privateExample = "PRIVATE_PAYLOAD"
~~~
