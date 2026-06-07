import React, { useEffect, useState } from 'react'
import api from './api'

export default function Updates(){
  const [updates, setUpdates] = useState([])
  const [tenantId, setTenantId] = useState('')
  const [version, setVersion] = useState('')
  const [artifact, setArtifact] = useState('')
  const [hmac, setHmac] = useState('')

  useEffect(()=>{ fetchUpdates() }, [])

  async function fetchUpdates(){
    try{
      const data = await api.get(`/api/v1/admin/updates`)
      setUpdates(data)
    }catch(e){ console.error(e) }
  }

  async function addUpdate(){
    try{
      await api.post(`/api/v1/admin/updates`, { tenant_id: tenantId, version, artifact_url: artifact, hmac })
      setTenantId(''); setVersion(''); setArtifact(''); setHmac('')
      fetchUpdates()
    }catch(e){ console.error(e) }
  }

  async function deactivate(v){
    try{
      await api.post(`/api/v1/admin/updates/deactivate`, { version: v })
      fetchUpdates()
    }catch(e){ console.error(e) }
  }

  return (
    <div>
      <h3>Updates</h3>
      <button onClick={fetchUpdates}>Refresh</button>
      <table border="1" cellPadding="6" style={{marginTop:8}}>
        <thead><tr><th>Version</th><th>Artifact</th><th>Active</th><th>Action</th></tr></thead>
        <tbody>
          {updates.map(u=> (
            <tr key={u.id}>
              <td>{u.version}</td>
              <td>{u.artifact_url}</td>
              <td>{String(u.is_active)}</td>
              <td><button onClick={()=>deactivate(u.version)}>Deactivate</button></td>
            </tr>
          ))}
        </tbody>
      </table>

      <h4>Add Update</h4>
      <div>
        <input placeholder="tenant id" value={tenantId} onChange={e=>setTenantId(e.target.value)} />
        <input placeholder="version" value={version} onChange={e=>setVersion(e.target.value)} style={{marginLeft:8}} />
        <input placeholder="artifact url" value={artifact} onChange={e=>setArtifact(e.target.value)} style={{marginLeft:8}} />
        <input placeholder="hmac" value={hmac} onChange={e=>setHmac(e.target.value)} style={{marginLeft:8}} />
        <button onClick={addUpdate} style={{marginLeft:8}}>Add</button>
      </div>
    </div>
  )
}
