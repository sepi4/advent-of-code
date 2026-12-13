import fs from 'node:fs/promises';

async function read(path: string) {
  const data = await fs.readFile(path, { encoding: 'utf8' });
  return data
}

async function main() {
  // const text = await read('example-01.txt')
  const text = await read('input-01.txt')
  const rows = text.split('\n')

  let m = new Map<number, number>()
  // count every number
  for (let row of rows) {
    if (row.trim().length === 0) continue
    let num = Number(row)
    let amount = m.get(num)
    if (amount) {
      m.set(num, amount + 1)
    } else {
      m.set(num, 1)
    }
  }
  // sort
  let arr = [...m].toSorted((a, b) => b[1] - a[1])
  let [a, b, c, ...rest] = arr
  let result = a[0] * b[0] * c[0]
  console.log('part1------')
  console.log(result)

  console.log('part2------')
  let arr2 = arr.toReversed()
  let [a2, b2, c2, ...rest2] = arr2
  result = a2[0] * b2[0] * c2[0]
  // console.log(a2, b2, c2)
  console.log(result)
}


await main()