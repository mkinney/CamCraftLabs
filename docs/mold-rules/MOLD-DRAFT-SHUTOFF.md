# MOLD-DRAFT-SHUTOFF

**Fires when.** A shut-off face named with `--shutoff` is closer to the pull than the limit: the angle to the pull that three quarters of the face's area reaches (an area-weighted lower quartile over its triangles, so no sliver triangle decides it; 0 deg: along the pull). A curved face counts as at a limit when it is up to 0.25 deg under it, because its facets lean less than the surface. One finding per face (a face named twice counts once), marked on the face, with its angle and limit; the face is left out of MOLD-DRAFT, but a textured one keeps MOLD-DRAFT-TEXTURE, which can ask more. `mold make` refuses shut-off faces: it splits the mold at one flat plane. The fix designs to about 7 deg, or moves the feature into the main parting plane (CamCraftLabs#623)

**Limit.** under 3 deg costly (Protolabs, Xometry); 3 to 5 deg a note: it molds but wears and flashes (two design notes give 5 deg as the floor and 7 deg to design to; costly against note is our own choice)
