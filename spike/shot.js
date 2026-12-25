const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:{width:1000,height:240},deviceScaleFactor:2});
await p.goto('file://'+__dirname+'/page.html');await p.evaluate(()=>document.fonts.ready);await p.screenshot({path:'out/chrome.png'});console.log(b.version());await b.close()})()
