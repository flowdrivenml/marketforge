let mut trace=meter::Trace::new(config.frame_limit.unwrap());
let mut turnover=0i128;
let result=runtime.block_on(run::<Bitget,_,_,1>(config,settings,|generation,index,batch|{
 let start=trace.start();
 assert_eq!((generation,index,batch.frame().trades.len()),(0,0,2));
 turnover+=batch.frame().trades.iter().map(|t|i128::from(t.price.units())*i128::from(t.quantity.units())).sum::<i128>();
 trace.commit(start,turnover)
}));
trace.finish();
result?;
Ok(())
