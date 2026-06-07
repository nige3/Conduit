const API_BASE = import.meta.env.VITE_API_BASE || ''

async function request(path, opts={}){
  const url = API_BASE + path
  const res = await fetch(url, Object.assign({headers:{'Content-Type':'application/json'}}, opts))
  if(!res.ok) throw new Error(`API error ${res.status}`)
  return res.json()
}

export default {
  get: (p) => request(p, {method:'GET'}),
  post: (p, body) => request(p, {method:'POST', body: JSON.stringify(body)}),
  delete: (p, body) => request(p, {method:'DELETE', body: JSON.stringify(body)}),
}
