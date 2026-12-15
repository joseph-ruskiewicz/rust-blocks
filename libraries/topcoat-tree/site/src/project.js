const tree=document.querySelector('.ttr'),editor=document.querySelector('.ted'),area=editor.querySelector('textarea')
let current='9',request=0
const files=new Map([[current,area.value]])
function label(){
 const row=tree.querySelector('[data-id="'+current+'"]')
 editor.querySelector('h1').textContent=row.querySelector('.ttr-name').textContent
 tree.querySelector('.active')?.classList.remove('active')
 row.classList.add('active')
}
label()
tree.addEventListener('treechange',label)
tree.addEventListener('treeopen',async e=>{
 const {id}=e.detail,token=++request
 if(!files.has(id)){
 try{
 const res=await fetch('/tree/file?id='+encodeURIComponent(id))
 if(!res.ok)throw Error()
 const content=await res.text()
 if(token!==request)return
 files.set(id,content)
 }catch{if(token===request)tree.querySelector('[role=status]').textContent="Could not open file";return}
 }
 files.set(current,area.value);current=id;label()
 area.value=files.get(id);area.dispatchEvent(new Event('input',{bubbles:true}))
 if(!editor.querySelector('h1').textContent.endsWith('.md'))editor.querySelector('[data-mode=Write]').click()
})
