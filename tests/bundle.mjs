// Run with node tests/bundle.mjs after build.ps1. Exercises the shipped Wasm
// with a simulated clock and minimal DOM. Browser layout needs a separate check.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import vm from 'node:vm'

const html = readFileSync(new URL('../web/index.html', import.meta.url), 'utf8')
const script = html.split('<script>')[1].split('</script>')[0]
const storage = new Map()
let now = 0
function boot() {
  const nodes = new Map(), events = {}
  let tick
  class Element {
    constructor(attrs = {}) {
      this.attrs = attrs
      this.textContent = this.value = ''
      this.offsetHeight = 46
    }
    set innerHTML(markup) {
      for (const [tag] of markup.matchAll(/<[a-z][^>]*\sid=["'][^"']+["'][^>]*>/gi)) {
        const attrs = Object.fromEntries([...tag.matchAll(/([\w-]+)=["']([^"']*)["']/g)].map(m => m.slice(1)))
        nodes.set(attrs.id, new Element(attrs))
      }
    }
    getAttribute(k) { return this.attrs[k] ?? null }
    setAttribute(k,v) { this.attrs[k] = v }
    removeAttribute(k) { delete this.attrs[k] }
    closest(q) { return q === '[data-act]' && this.attrs['data-act'] ? this : null }
  }
  nodes.set('app', new Element())
  const get = id => nodes.get(id) ?? null
  vm.runInNewContext(script, {
    console, TextDecoder, TextEncoder, atob, Date: {now: () => now},
    document: {currentScript:null, getElementById: get, addEventListener: (k,f) => {events[k]=f}},
    window: {setInterval: (f,ms) => {assert.ok(ms <= 1000); tick=f; return 1}},
    localStorage: {getItem: k => storage.get(k) ?? null, setItem: (k,v) => storage.set(k,v)}
  })
  return {
    get, click: id => events.click({target:get(id)}),
    progress(...expected) {
      assert.deepEqual(expected.map((_,i)=>get('r'+i).attrs['data-progress']),expected)
    },
    toggle(i) { events.click({target:new Element({'data-act':'toggle','data-i':String(i)})}) },
    input(id,v) { get(id).value=v; events.input({target:get(id)}) },
    totals(ms,heat,elapsed,energy) {
      now=ms
      tick()
      assert.deepEqual(['total-heat','elapsed','energy'].map(id=>get(id).textContent),[heat,elapsed,String(energy)])
    }
  }
}

let app=boot()
app.progress('pending','pending','pending')
assert.equal(app.get('app').attrs['data-phase'],'Ready')
app.totals(0,'00:00','00:00',0)
app.input('final-mass','12.5')
app.input('final-mass','')
app.click('advance')
app.progress('completed','running','pending')
assert.equal(app.get('app').attrs['data-phase'],'Microwave')
for(let i=1;i<=59;i++){
  const t='00:'+String(i).padStart(2,'0')
  app.totals(i*1000,t,t,300*i)
}
app.totals(84000,'01:00','01:24',18000)
assert.equal(app.get('app').attrs['data-phase'],'Interval')
app=boot()
assert.equal(app.get('app').attrs['data-phase'],'Interval')
app.progress('completed','running','pending')
app.click('finish')
app.totals(90000,'01:00','01:24',18000)
app.progress('completed','completed','pending')
assert.equal(app.get('finish-phase').textContent,'Stopped')
assert.equal(app.get('app').attrs['data-phase'],'Stopped')
app.input('final-temp','82.5')
app=boot()
assert.equal(app.get('final-temp').value,'82.5')
assert.equal(app.get('final-mass').value,'')
app.click('advance')
app.progress('completed','completed','running','pending')
app.input('final-mass','0')
app.totals(92000,'01:02','01:26',18600)
app.click('finish')
app.click('export')
const doc=JSON.parse(decodeURIComponent(app.get('export').attrs.href.split(',')[1]))
assert.equal(doc.roasted_mass,0)
assert.equal(doc.bean_temp,82.5)
assert.equal(doc.rows[2].seconds,2)
assert.equal(doc.running_since_ms,null)
// Simulate a v1 log without the new skipped flag and restore alternate units.
for (const row of doc.rows) delete row.skipped
doc.units={fahrenheit:true, ounces:true}
storage.set([...storage.keys()][0],JSON.stringify(doc))
app=boot()
app.totals(100000,'01:02','01:26',18600)
assert.equal(app.get('final-temp').value,'180.5')
app.input('final-temp','32')
app.input('final-mass','1')
app.click('export')
const metric=JSON.parse(decodeURIComponent(app.get('export').attrs.href.split(',')[1]))
assert.equal(metric.bean_temp,0)
assert.ok(Math.abs(metric.roasted_mass-28.349523125)<1e-6)
app.toggle(3)
app.progress('completed','completed','completed','disabled','pending')
app.click('advance')
app.toggle(3)
app.progress('completed','completed','completed','skipped','running','pending')
app.click('advance')
app.progress('completed','completed','completed','skipped','completed','running')
console.log('Bundled Wasm passed timers, finish, optional measurements, restore, resume and JSON checks.')
