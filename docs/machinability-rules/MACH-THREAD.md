# MACH-THREAD

**Check.** a named thread: tap less often stocked, no standard tap, left-hand, under 2 mm, deeper than 2 (note) or 3 (costly) diameters, too little room below a blind thread, a tough material

**The tap by the kind of the hole (CamCraftLabs#1288).** Through hole: in the machine a spiral-point tap, which pushes the chips ahead and out; by hand a plain hand tap. Blind hole: in the machine a spiral-flute tap, which pulls the chips up; by hand a plain hand tap; not a spiral-point tap, which pushes the chips to the bottom. In a material with short chips (`short_chips` in `materials.json`: free-cutting brass and gray cast iron) a blind hole takes a plain hand tap with straight flutes in the machine too. A pipe thread gets no such advice. A tapped blind hole of the part with less than `max_through_floor_ratio` diameters of material below it, where a drill would come out square on an outside face, also gets the question "Can the hole go right through?". A thread that is only named in the settings has no place on the part, so it gets no question. The shop report has the same words under "Taps".

**Severity.** note or costly; each finding names the tool that fits, or says no standard tap does
