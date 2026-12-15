import fs from 'node:fs/promises';

async function read(path: string) {
  const data = await fs.readFile(path, { encoding: 'utf8' });
  return data
}

async function main() {
  // const text = await read('example-01.txt')

//   let input = `#####
// #####
// #####
// #####
// #####`;


// let input = `#######
// #######
// #######
// #######
// #######
// #######
// #######`;

  let input = await read('../input-03.txt')
  const lines = input.split('\n')

  let amount = 0
  let height = lines.length
  let width = lines[0].length
  for (let size = 1; size < height; size++) {
    // console.log(`size ${size}`)
    for (let dx = 0; dx < size; dx++) {
      let dy = size - dx
      // console.log(`dy=${dy}, dx=${dx}`)
      let arr = [
        [dy, dx,],
        [-dx, dy,],
        [-dy, -dx,],
        [dx, -dy,],
      ]
      for (let sy = 0; sy < height; sy++) {
        for (let sx = 0; sx < width; sx++) {
          // console.log('start:', sy, sx)
          let y = sy
          let x = sx 
          let coords = []
          let ok = true
          for (let [a, b] of arr) {
            y += a
            x += b
            coords.push([y, x])
            // check if over the limits
            if (lines[y] === undefined || lines[0][x] === undefined) {
              ok = false
              break
            }
          }
          if (ok && coords.every(([a,b]) => lines[a][b] === '#')) {
            amount++
          }
        }
      }
    }
    console.log()
    console.log(amount)
  }
}

main()