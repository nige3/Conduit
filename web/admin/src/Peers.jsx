import React, { useEffect, useState } from 'react'
import api from './api'

export default function Peers(){
  const [connectorId, setConnectorId] = useState('test-connector-1')
  const [peers, setPeers] = useState([])
  const [pub, setPub] = useState('')
  const [allowed, setAllowed] = useState('')
  const [endpoint, setEndpoint] = useState('')

  useEffect(()=>{ fetchPeers() }, [])

  async function fetchPeers(){
    try{
      const data = await api.get(`/api/v1/connectors/${connectorId}/peers`)
      setPeers(data)
    }catch(e){ console.error(e) }
  }

  async function addPeer(){
    try{
      await api.post(`/api/v1/admin/peers`, { connector_id: connectorId, public_key: pub, allowed_ips: allowed, endpoint })
      setPub(''); setAllowed(''); setEndpoint('')
      fetchPeers()
    }catch(e){ console.error(e) }
  }

  async function removePeer(key){
    try{
      await api.delete(`/api/v1/admin/peers`, { public_key: key })
      fetchPeers()
    }catch(e){ console.error(e) }
  }

  return (
    <div>
      <h3>Peers</h3>
      <div style={{marginBottom:8}}>
        <label>Connector ID: <input value={connectorId} onChange={e=>setConnectorId(e.target.value)} /></label>
        <button onClick={fetchPeers} style={{marginLeft:8}}>Refresh</button>
      </div>
      <table border="1" cellPadding="6">
        <thead><tr><th>Public Key</th><th>Allowed</th><th>Endpoint</th><th>Action</th></tr></thead>
        <tbody>
          {peers.map(p=> (
            <tr key={p.public_key}>
              <td>{p.public_key}</td>
              <td>{p.allowed_ips}</td>
              <td>{p.endpoint}</td>
              <td><button onClick={()=>removePeer(p.public_key)}>Remove</button></td>
            </tr>
          ))}
        </tbody>
      </table>
      <h4>Add Peer</h4>
      <div>
        <input placeholder="public key" value={pub} onChange={e=>setPub(e.target.value)} />
        <input placeholder="allowed ips" value={allowed} onChange={e=>setAllowed(e.target.value)} style={{marginLeft:8}} />
        <input placeholder="endpoint" value={endpoint} onChange={e=>setEndpoint(e.target.value)} style={{marginLeft:8}} />
        <button onClick={addPeer} style={{marginLeft:8}}>Add</button>
      </div>
    </div>
  )
}
