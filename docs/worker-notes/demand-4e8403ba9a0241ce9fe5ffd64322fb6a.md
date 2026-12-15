I will inspect the plan and Ada error formatting code to locate the unproved range conversion.
I will first add or identify a regression test, then make a narrow fix within the Ada task scope.
I will run focused Ada checks and the declared project gate, recording results and any limitations here.
Located the failing conversion in the 20-digit formatting loop; running the unchanged silver proof to reproduce it before editing. The existing AUnit contract already covers zero and Count'Last.
