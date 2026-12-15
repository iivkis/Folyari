import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const css=readFileSync(new URL('../src/lib/ui/tokens.css',import.meta.url),'utf8');
/** @param {string} name */
function color(name){
  const match=css.match(new RegExp('--'+name+':\\s*(#[0-9a-f]{6});','i'));
  assert.ok(match,'Missing color '+name);
  return match[1];
}
/** @param {string} hex */
function luminance(hex){
  const rgb=[1,3,5].map(i=>parseInt(hex.slice(i,i+2),16)/255)
    .map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4);
  return rgb[0]*.2126+rgb[1]*.7152+rgb[2]*.0722;
}
test('night and solar light palette maintains readable token contrast',()=>{
  const pairs=[["on-accent","accent"],["on-accent","accent-hover"],["accent","surface-panel"],["accent","surface-header"],["accent","surface-canvas"],["text-primary","surface-canvas"],["text-primary","surface-panel"],["text-primary","surface-input"],["text-primary","surface-hover"],["text-secondary","surface-header"],["text-muted","surface-panel"],["text-muted","surface-header"],["accent-light","surface-selected"],["accent-light","surface-header"],["accent-ink","surface-header"],["accent-ink","surface-panel"],["danger","surface-panel"],["danger","surface-input"],["warning","surface-panel"],["success","surface-header"]];
  for(const [foreground,background] of pairs){
    const a=luminance(color(foreground)),b=luminance(color(background));
    const ratio=(Math.max(a,b)+.05)/(Math.min(a,b)+.05);
    assert.ok(ratio>=4.5,foreground+' / '+background+': '+ratio.toFixed(2));
  }
  assert.equal(color('surface-canvas'),'#050916');
  assert.equal(color('accent-light'),'#ffda63');
  assert.equal(color('border-focus'),'#ffe875');
  assert.equal(color('surface-panel'),'#0f1930');
  assert.equal(color('accent'),'#ffc34d');
  assert.equal(color('danger'),'#ff9689');
  for(const name of ['surface-canvas','surface-input','surface-panel','surface-header','surface-hover','border-subtle','border-strong']){
    const [r,g,b]=[1,3,5].map(i=>parseInt(color(name).slice(i,i+2),16));
    assert.ok(b>g && g>=r && b-g>=10,name+' must remain distinctly blue');
  }
  for(const name of ['accent','accent-hover','accent-light','border-focus','warning']){
    const [r,g,b]=[1,3,5].map(i=>parseInt(color(name).slice(i,i+2),16));
    assert.ok(r>=245 && g>=185 && b<=125 && r>g && g-b>=100 && r-g<=75,name+' must remain saturated golden-yellow, not beige or red-orange');
  }
});
