import React, { useState } from 'react'
import Peers from './Peers'
import Updates from './Updates'

export default function App() {
  const [view, setView] = useState('peers')
  return (
    <div style={{fontFamily: 'Arial, sans-serif', padding: 20}}>
      <h2>Conduit Admin</h2>
      <nav style={{marginBottom: 12}}>
        <button onClick={() => setView('peers')}>Peers</button>
        <button onClick={() => setView('updates')} style={{marginLeft:8}}>Updates</button>
      </nav>
      <main>
        {view === 'peers' ? <Peers /> : <Updates />}
      </main>
    </div>
  )
}
