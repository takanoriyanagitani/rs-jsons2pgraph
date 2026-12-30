#!/bin/zsh

wsm="./jsons2pgraph.wasm"

run_wasi() {
	cat /dev/stdin |
		wasmtime \
			run \
			"${wsm}"
}

input1() {
  jq -c -n '{
    nodes: [
      {name:"Root",id:42},
      {name:"Asia",id:634}
    ],
    edges: [
      [0,1]
    ],
  }'
}

input1 | run_wasi | bat --language=dot
