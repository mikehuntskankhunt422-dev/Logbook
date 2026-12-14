const {chromium}=require('playwright');const fs=require('fs');
(async()=>{
const b=await chromium.launch();const src=fs.readFileSync('build/icon.png').toString('base64');
const sizes=[16,24,32,48,64,128,256],pngs=[];
for(const s of sizes){const p=await b.newPage({viewport:{width:s,height:s}});
await p.setContent(`<body style="margin:0;background:transparent"><img src="data:image/png;base64,${src}" style="width:${s}px;height:${s}px;display:block">`);
pngs.push(await p.screenshot({omitBackground:true}));await p.close();}
await b.close();
// ICO with PNG entries
const head=Buffer.alloc(6);head.writeUInt16LE(0,0);head.writeUInt16LE(1,2);head.writeUInt16LE(sizes.length,4);
let off=6+16*sizes.length;const dir=[];
sizes.forEach((s,i)=>{const e=Buffer.alloc(16);e[0]=s>=256?0:s;e[1]=s>=256?0:s;e.writeUInt16LE(1,4);e.writeUInt16LE(32,6);e.writeUInt32LE(pngs[i].length,8);e.writeUInt32LE(off,12);off+=pngs[i].length;dir.push(e)});
fs.writeFileSync('build/icon.ico',Buffer.concat([head,...dir,...pngs]));
// embed icon + version info
const R=await import('resedit');const ResEdit=R.default||R;
const exePath='dist/win-unpacked/Ratio Finder.exe';
const exe=ResEdit.NtExecutable.from(fs.readFileSync(exePath),{ignoreCert:true});
const res=ResEdit.NtExecutableResource.from(exe);
const ico=ResEdit.Data.IconFile.from(fs.readFileSync('build/icon.ico'));
const groups=ResEdit.Resource.IconGroupEntry.fromEntries(res.entries);
const gid=groups.length?groups[0].id:1,lang=groups.length?groups[0].lang:1033;
ResEdit.Resource.IconGroupEntry.replaceIconsForResource(res.entries,gid,lang,ico.icons.map(i=>i.data));
const vi=ResEdit.Resource.VersionInfo.fromEntries(res.entries)[0];
vi.setStringValues({lang:1033,codepage:1200},{FileDescription:'Ratio Finder',ProductName:'Ratio Finder',CompanyName:'Ratio Finder',LegalCopyright:'MIT License',OriginalFilename:'Ratio Finder.exe',InternalName:'Ratio Finder'});
vi.removeStringValue({lang:1033,codepage:1200},'Comments');
vi.setFileVersion(1,0,0,0,1033);vi.setProductVersion(1,0,0,0,1033);vi.outputToResourceEntries(res.entries);
res.outputResource(exe);fs.writeFileSync(exePath,Buffer.from(exe.generate()));
console.log('ok',fs.statSync('build/icon.ico').size);
})();
