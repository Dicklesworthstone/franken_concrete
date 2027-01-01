"""The cars that stood round San Antonio's plants when the photograph was taken: where, which way, and of what colour.

`LOTS` says where cars stand in rows and which way they face, as anybody sees it in the photograph. Within a lot every place
for a car is held against the ground and against the gaps beside it, and the arrangement that fits best without two cars in
one place is kept. What 0.6 m to a point don't show is made up: the body of each car, and which of its ends is the front.

`make.py` calls `add` in its step `rounds`. That writes `cars` into `round-N.json`, and the photograph without them, without
what drove on the roads and, by `emptied.py`, without what stood in two of the yards into ../media/air. What was driving is
not put back: that part of the page runs forty times as fast as life.
"""

import base64, json, math, pathlib

import numpy as np
import PIL.Image, PIL.ImageDraw
import scipy.ndimage as nd
import shapely, shapely.affinity

import shades
import tops
from emptied import emptied

HERE = pathlib.Path(__file__).resolve().parent
# Metres to a side of the photograph, points to a metre where the cars are looked for, and a car, m.
WIDE, K = 1600, 6
LONG, ACROSS = 4.7, 1.85
# By plant: the corners of each lot in metres east and north of the photograph's south-west corner, and which way its cars
# face, in degrees against the clock from east. `ground` is the colour between them where hardly any of it shows.
LOTS = {
    0: [
        # Before the hall across the road.
        ([(712.6, 930), (762, 862), (757, 858), (707.4, 926)], 36, {"apart": 11, "full": 0.4}),
        ([(731, 930), (754, 939), (760, 934), (754, 926), (738.7, 922)], 123, {"apart": 11, "full": 0.4}),
        ([(750.8, 900), (771.6, 898.5), (775, 877.7), (769.9, 874.3), (749, 891.6)], 35, {"apart": 11, "full": 0.4}),
        ([(782, 908), (789, 901), (785, 895), (778, 902)], 36, {"apart": 11, "full": 0.4}),
        ([(776, 857), (793, 865), (795, 859), (779, 850)], 120, {"apart": 11, "full": 0.4}),
    ],
    1: [
        ([(695, 731), (727, 731), (727, 720), (695, 720)], 60, {}),
        ([(691, 714.5), (727, 714.5), (727, 703), (696, 703)], 122, {}),
        ([(682.5, 696), (718, 696), (718, 684), (682.5, 684)], 60, {}),
        ([(683, 679.5), (723, 679.5), (723, 672.5), (683, 672.5)], 122, {}),
        ([(740, 808.5), (764, 808.5), (764, 793), (740, 793)], 122, {}),
        ([(740, 787), (764, 787), (764, 774), (740, 774)], 62, {}),
        ([(740, 769.5), (764, 769.5), (764, 758.5), (740, 758.5)], 122, {}),
        ([(740, 752.5), (764, 752.5), (764, 741), (740, 741)], 62, {}),
        ([(740, 735.5), (764, 735.5), (764, 724), (740, 724)], 122, {}),
        ([(740, 824.5), (765, 824.5), (765, 813.5), (740, 813.5)], 122, {}),
        ([(739, 840.5), (765, 840.5), (765, 829.5), (739, 829.5)], 62, {}),
        ([(740, 859), (762, 859), (762, 847), (740, 847)], 122, {}),
        ([(739, 878.5), (765, 878.5), (765, 866.5), (739, 866.5)], 62, {}),
        ([(740, 897), (762, 897), (762, 886), (740, 886)], 122, {}),
        ([(739, 917), (752, 917), (752, 906), (739, 906)], 122, {}),
        ([(774, 799), (781.5, 799), (781.5, 748), (773.5, 748)], 0, {}),
        ([(723.5, 781), (730, 781), (730, 751), (723.5, 751)], 0, {}),
        ([(675.5, 728.5), (682, 728.5), (682, 712), (675.5, 712)], 0, {}),
        ([(723.5, 980), (730.5, 980), (730.5, 962), (723.5, 962)], 20, {}),
        ([(723.5, 938), (730.5, 938), (730.5, 894), (723.5, 894)], 15, {}),
        ([(710.5, 984), (722, 984), (722, 979), (710.5, 979)], 88, {}),
        ([(773, 874), (780, 874), (780, 820), (774, 820)], 0, {}),
        ([(911, 970), (963, 970), (963, 962), (911, 962)], 90, {}),
        ([(910, 957), (963, 957), (963, 949.5), (910, 949.5)], 90, {}),
        ([(911, 1017), (961, 1017), (961, 1009.5), (911, 1009.5)], 90, {}),
        ([(954, 1004.5), (961, 1004.5), (961, 997), (954, 997)], 90, {}),
        ([(896, 1038), (902.5, 1038), (902.5, 995), (896, 995)], 0, {}),
        ([(895.5, 950), (902.5, 950), (902.5, 936), (895.5, 936)], 0, {}),
        ([(970, 1036), (976.5, 1036), (976.5, 953), (970, 953)], 0, {}),
        ([(853, 950), (866, 950), (866, 945), (853, 945)], 95, {}),
        ([(937, 886), (999, 886), (999, 879), (937, 879)], 88, {}),
        ([(937, 871.5), (1006, 871.5), (1006, 865), (937, 865)], 88, {}),
        ([(890, 880.5), (897, 880.5), (897, 876.5), (890, 876.5)], 0, {}),
        ([(826.5, 721.5), (833, 721.5), (832.5, 685), (826, 685)], 0, {}),
        ([(858, 728), (865, 728), (864.5, 684), (858, 684)], 0, {}),
        ([(837, 729), (852, 729), (852, 724.5), (837, 724.5)], 0, {}),
        ([(741, 593.5), (759.5, 593.5), (759.5, 577.5), (741, 577.5)], 88, {}),
        ([(779.5, 587), (786, 587), (786, 568), (779.5, 568)], 0, {}),
        ([(744, 573), (774, 573), (774, 567), (744, 567)], 88, {}),
        ([(761, 605), (773.5, 605), (773.5, 599), (761, 599)], 88, {}),
    ],
    2: [
        ([(787.5, 739.5), (826, 735.5), (822, 692), (785, 693)], -6, dict(ground=(178, 172, 172), near=2.3)),
        ([(829.5, 737), (832.5, 737), (827, 692), (823.5, 692)], 84, {}),
        ([(812, 774), (830.5, 774), (831, 751), (813, 751)], -3, {}),
        ([(801.5, 781.5), (809.5, 781.5), (809.5, 764), (801.5, 764)], -2, {}),
        ([(790, 769), (801.5, 769), (801.5, 757), (790, 757)], 85, {}),
        ([(845.5, 731), (852, 731), (849.5, 684), (843, 684)], -5, dict(ground=(105, 100, 108))),
        ([(852, 731), (862.5, 730), (861.5, 709), (851.5, 709)], 83, dict(ground=(105, 100, 108))),
        ([(788.5, 672.5), (810, 670), (808.5, 648.5), (786, 650)], -5, dict(ground=(125, 120, 125))),
        ([(816.5, 669), (823, 668.5), (821, 648), (815, 648)], -5, dict(ground=(125, 120, 125))),
        ([(786, 641), (819.5, 640.5), (818, 623.5), (784, 625.5)], 84, dict(ground=(120, 116, 122))),
        ([(888, 801), (914, 799.5), (914, 796.5), (888, 798)], -3, {}),
        ([(960, 596), (966.5, 596), (966, 579.5), (959.5, 579.5)], -3, {}),
        ([(761.5, 739), (775, 738), (781, 736), (781, 722), (768, 722), (761.5, 730)], -4, {}),
        ([(770, 707.5), (778, 707.5), (778, 703), (770, 703)], 0, {}),
        ([(619, 680), (640.5, 677.5), (640, 671.5), (619, 673)], 84, {}),
        ([(669.5, 684), (677.5, 684), (674.5, 644.5), (669, 644.5)], -5, {}),
        ([(660.5, 705.5), (672.5, 705), (672.5, 699.5), (660.5, 699.5)], 86, {}),
        ([(702.5, 698), (735.5, 693.5), (735, 690.5), (702.5, 694.5)], -8, {}),
        ([(758, 693.5), (769.5, 693), (769.5, 689.5), (758, 690)], -4, {}),
        ([(691, 702), (698, 702), (698, 698), (691, 698)], 0, {}),
        ([(641, 703.5), (652, 703), (652, 700), (641, 700)], -5, {}),
        ([(673.5, 795), (680.5, 795), (680.5, 788.5), (673.5, 788.5)], 88, {}),
        ([(640, 872), (646.5, 872), (645.5, 856.5), (639.5, 856.5)], -3, {}),
        ([(749.5, 1038), (762, 1038), (759, 963), (744.5, 963)], -2, {}),
        ([(762.5, 1014), (778.5, 1008), (778.5, 970), (761.5, 970)], -2, {}),
        ([(785, 992), (798, 992), (797, 965), (781, 965)], -2, {}),
        ([(752, 964), (783, 963), (783, 959.5), (752, 960.5)], -2, {}),
        ([(624, 1018), (636.5, 1018), (634, 991), (622.5, 996)], -4, {}),
        ([(655, 999.5), (661.5, 999.5), (661.5, 980), (655, 980)], -2, {}),
        ([(938.5, 1004), (945.5, 1004), (942.5, 975), (936.5, 975)], -3, {}),
    ],
    3: [
        # The rows before the warehouses, and the offices beside them.
        ([(764, 685), (816, 663.5), (813, 656), (761, 677.5)], 67, {}),
        ([(764, 669), (793, 659), (791.7, 652.5), (762.5, 661.7)], 67, {}),
        ([(730, 683), (738, 680), (736, 673), (728, 676)], 67, {}),
        ([(752, 674), (758, 671), (756, 664), (750, 667)], 67, {}),
        ([(799, 654), (806, 651), (804, 644), (797, 647)], 67, {}),
        ([(710, 647.5), (742.5, 634), (741, 631), (709, 643)], 157, {}),
        ([(753, 625), (780, 615), (775, 605), (758, 608)], 70, {}),
        ([(778, 595), (787.5, 593), (781.7, 576.7), (774, 577.5)], 160, {}),
        ([(823, 640), (845, 631), (843, 626), (821.7, 634)], 67, {}),
        ([(841.7, 615), (847.5, 613), (845, 603), (840, 605)], 157, {}),
        ([(853, 618), (861, 616.7), (851.7, 593), (846.7, 595)], 157, {}),
        ([(829, 588), (835, 586.7), (829, 571.7), (824, 573)], 157, {}),
        # The shops across the freeway.
        ([(1017.5, 683), (1039, 733), (1078, 735), (1054, 676), (1040, 679)], 157, {}),
        ([(967, 572), (1012, 676), (1021, 672), (1024, 664), (1042, 658), (1014, 592), (1000, 588)], 157, {}),
        ([(956, 545), (969, 574), (1001, 570), (1001, 556), (984, 548), (972, 549)], 157, {}),
        ([(993, 539), (1027, 525), (1025, 520), (991, 534)], 67, {}),
        ([(984, 529), (1020, 514), (1017, 508), (982, 523)], 67, {}),
        ([(1010, 578), (1037, 567), (1035, 561), (1008, 572)], 67, {}),
        ([(949, 501.5), (991.6, 486.7), (988, 475), (996.5, 465.5), (994, 460.5), (988, 455.6), (982, 437.6), (957, 449), (945.8, 450.7), (937.6, 465.5)], 67, {}),
        ([(993, 491), (1000.6, 488), (994, 473.6), (988, 476)], 157, {}),
        ([(997, 459), (1004, 456.5), (991.6, 429.5), (986, 432)], 157, {}),
        ([(919, 457), (926, 455), (917, 436), (911, 438)], 157, {}),
        ([(934, 446), (959, 437.5), (956, 432), (932, 441)], 67, {}),
        ([(966, 433.5), (977, 430), (972, 421), (964, 424)], 67, {}),
        ([(983, 424), (990, 421), (977, 400), (971, 402)], 157, {}),
        ([(1061, 446), (1075, 441), (1066, 413), (1053, 417)], 157, {}),
        ([(1107.5, 891.7), (1132, 890), (1119.7, 849), (1091.8, 840)], 157, {}),
        ([(1144, 884), (1151, 882), (1160, 857.6), (1153, 857.6)], 160, {}),
        ([(1126.7, 850.6), (1156.4, 838.4), (1154.6, 812), (1144, 798), (1119.7, 807), (1119.7, 826)], 67, {}),
        # The works in the west.
        ([(452, 828), (517, 800), (514, 793), (449, 821)], 67, {}),
        ([(422, 823), (501.7, 789), (493, 761), (487, 746), (478.7, 723), (470, 713), (432.6, 727.5), (384, 750.6), (382, 757), (399, 790), (409.5, 807)], 67, {}),
    ],
    4: [
        # The two offices beside the plant.
        ([(760, 773), (833, 781.5), (833, 772), (760, 763.5)], 97, {}),
        ([(870, 785.5), (944, 794.5), (943.5, 789), (870, 779.5)], 72, {}),
        ([(871, 745.5), (893, 748), (893, 738.5), (871, 736.5)], 95, {}),
        ([(898, 745.5), (957, 752.5), (957, 744.5), (898, 738.5)], 95, {}),
        ([(880, 729.5), (894, 731), (894, 721.5), (880, 720.5)], 95, {}),
        ([(909.5, 733.5), (937, 736.5), (937, 727), (909.5, 725.5)], 95, {}),
        ([(811, 735.5), (829, 737), (829, 728), (811, 727)], 97, {}),
        ([(811, 720), (820, 720), (820, 711), (811, 711)], 95, {}),
        ([(784, 717), (790, 717), (790, 709), (784, 709)], 95, {}),
        ([(848, 724), (856, 724), (856, 717), (848, 717)], 95, {}),
        ([(859, 753.5), (868, 753.5), (867, 746.5), (859, 746.5)], 5, {}),
        # The shops in the west.
        ([(520, 800), (527, 800), (527, 731), (520, 731)], 0, {}),
        ([(530.5, 785), (543, 785), (543, 737), (530.5, 737)], 0, {}),
        ([(544, 761), (548, 761), (548, 751), (544, 751)], 93, {}),
        ([(529, 726), (538, 726), (538, 713), (529, 713)], 0, {}),
        ([(466, 725.5), (511, 725.5), (511, 719), (466, 719)], 92, {}),
        ([(490, 709.5), (525, 709.5), (525, 703), (490, 703)], 0, {}),
        ([(494, 698.5), (536, 698.5), (536, 694), (494, 694)], 0, {}),
        ([(548, 710), (554, 710), (554, 690), (545, 690)], 0, {}),
        ([(472, 681), (543, 689), (543, 679.5), (472, 671)], 97, {}),
        ([(470, 789), (475, 789), (475, 776), (470, 776)], 92, {}),
        ([(480.5, 794), (487, 794), (487, 772), (480.5, 772)], 0, {}),
        # The round hall in the south-west.
        ([(460, 565), (500, 569), (500, 561.5), (460, 557.5)], 95, {}),
        ([(503, 568), (518, 569.5), (518, 562), (503, 561)], 95, {}),
        ([(482.5, 551.5), (494, 552.5), (494, 545.5), (482.5, 544.5)], 95, {}),
        ([(512, 556), (531, 558), (531, 551), (512, 549)], 95, {}),
        ([(510.5, 547.5), (524, 548.5), (524, 541.5), (510.5, 540.5)], 95, {}),
        ([(533, 549), (542.5, 549.5), (542.5, 542.5), (533, 542)], 95, {}),
        ([(538, 558), (556, 559), (556, 551), (538, 550)], 95, {}),
        ([(515, 535), (529, 536), (529, 528), (515, 527)], 95, {}),
        ([(459, 526), (467, 526), (467, 519), (459, 519)], 95, {}),
        ([(539, 531), (546, 531), (546, 513), (539, 513)], 170, {}),
        ([(564, 515.5), (573, 514), (573, 508), (564, 509)], 90, {}),
        ([(576, 510), (584, 510), (584, 500), (576, 500)], 0, {}),
        ([(579, 494), (587, 494), (587, 468), (579, 468)], 0, {}),
        ([(564, 491), (573, 491), (573, 470), (564, 470)], 0, {}),
        ([(535.5, 486), (543, 486), (543, 466), (535.5, 466)], 0, {}),
        ([(463, 482), (482, 484), (482, 474), (463, 472)], 80, {}),
        ([(484, 470), (490, 470), (490, 456), (484, 456)], 0, {}),
        ([(506, 468), (513, 468), (513, 458), (506, 458)], 0, {}),
        ([(442, 477), (450, 477), (450, 450), (442, 450)], 0, {}),
        ([(527, 451), (566, 455), (566, 446), (527, 441)], 80, {}),
    ],
}


def cars_of(photo, ring, turn, more):
    """The cars of a lot: x, y, turn and colour, m from the south-west corner."""
    ring = np.array(ring, float)
    q = photo.shape[0] / WIDE
    # Only the photograph round the lot, with its curve between the points worked out once.
    (x0, y0), (x1, y1) = ring.min(0) - 12, ring.max(0) + 12
    left, top_ = max(0, int(x0 * q)), max(0, int((WIDE - y1) * q))
    near_ = photo[top_:int((WIDE - y0) * q) + 1, left:int(x1 * q) + 1]
    curves = [nd.spline_filter(near_[..., i], order=3) for i in range(3)]
    best = None
    # Which way exactly they face: whichever of a few directions near the given one the gaps agree with most.
    for off in (-6, -4, -2, 0, 2, 4, 6):
        t = math.radians(turn + off)
        c, s = math.cos(t), math.sin(t)
        # Along a car and across it, from the lot's first corner.
        uv = (ring - ring[0]) @ np.array([[c, -s], [s, c]])
        (u0, v0), (u1, v1) = uv.min(0) - 3, uv.max(0) + 3
        nu, nv = int((u1 - u0) * K), int((v1 - v0) * K)
        U, V = np.meshgrid(u0 + (np.arange(nu) + 0.5) / K, v0 + (np.arange(nv) + 0.5) / K)
        X, Y = ring[0][0] + U * c - V * s, ring[0][1] + U * s + V * c
        part = np.stack([nd.map_coordinates(curves[i], [(WIDE - Y) * q - 0.5 - top_, X * q - 0.5 - left], order=3, mode="nearest", prefilter=False) for i in range(3)], -1)
        im = PIL.Image.new("L", (nu, nv))
        PIL.ImageDraw.Draw(im).polygon([((a - u0) * K, (b - v0) * K) for a, b in uv], fill=1)
        # A car's middle can't lie at the very edge.
        inside = nd.binary_erosion(np.asarray(im) > 0, iterations=round(0.6 * K))
        f = part.mean(-1) + 1.2 * np.maximum(0, part.max(-1) - part.min(-1) - 22)
        box = lambda g, a, b: nd.uniform_filter(g, (max(1, round(b * K)), max(1, round(a * K))), mode="nearest")
        mid, gap, tip = box(f, LONG - 0.8, ACROSS - 0.5), box(f, LONG - 1.2, 0.5), box(f, 0.5, ACROSS - 0.5)
        o, e = round(1.25 * K), round((LONG / 2 + 0.35) * K)
        score = 0.65 * (mid - 0.5 * (np.roll(gap, o, 0) + np.roll(gap, -o, 0))) + 0.35 * (mid - 0.5 * (np.roll(tip, e, 1) + np.roll(tip, -e, 1)))
        worth = np.sort(np.abs(score[inside]))[-max(1, inside.sum() // 20):].mean()
        if best is None or worth > best[0]:
            best = worth, t, score, part, inside, u0, v0, c, s
    _, t, score, part, inside, u0, v0, c, s = best
    ground = np.array(more["ground"], float) if "ground" in more else np.median(part[inside], 0)
    hl, hw = round(LONG / 2 * K), round(ACROSS / 2 * K)
    # What a place is worth: how much of it isn't ground, and how well the gaps round it agree.
    apart = np.abs(part - ground).max(-1)
    stuff = nd.uniform_filter((apart > more.get("apart", 24)).astype(float), (2 * hw - 3, 2 * hl - 5))
    # A lot too shallow for two rows has one, whose middle line is where the gaps between cars show best.
    wide = np.where(inside.any(1), inside.shape[1] - 1 - inside[:, ::-1].argmax(1) - inside.argmax(1), 0) / K
    if np.median(wide[wide > 0]) < 9.5:
        middle = np.where(wide > 0, inside.argmax(1) + wide * K / 2, 0)
        from_ = (np.arange(inside.shape[1])[None] - middle[:, None]) / K
        clear = np.clip(np.abs(score), 0, 40) * stuff * inside
        lines = np.arange(-4, 4.01, 0.25)
        line = lines[np.argmax([(clear * (np.abs(from_ - d) < 0.4)).sum() for d in lines])]
        inside = inside & (np.abs(from_ - line) < 1.1)
    # What is even all over, as a wall's shade is, has nothing between one car and the next.
    inside = inside & (np.abs(score) > 2.5)
    worth = np.where(inside & (stuff > more.get("full", 0.5)), 0.7 * stuff + np.clip(np.abs(score) / 30, 0, 1) - np.clip(-score / 120, 0, 0.25), -1)
    top = worth == nd.maximum_filter(worth, (round(0.5 * K) | 1, round(0.7 * K) | 1))
    top[::2, ::4] = True
    vs, us = np.nonzero(top & (worth > 0.3))
    if not len(vs):
        return []
    value = worth[vs, us]
    near = (np.abs(us[:, None] - us[None]) < (LONG - 0.3) * K) & (np.abs(vs[:, None] - vs[None]) < (more.get("near", 2.4) - 0.3) * K)
    np.fill_diagonal(near, False)
    clash = [np.nonzero(r)[0] for r in near]
    on = np.zeros(len(vs), bool)
    # One is swapped for those in its way if all of them together are worth more then, and early on also if a little less.
    random = np.random.default_rng(3)
    most, kept, total, steps = -1, on, 0.0, 40 * len(vs)
    for step in range(steps):
        i = random.integers(len(vs))
        if on[i]:
            continue
        off = clash[i][on[clash[i]]]
        gain = value[i] - value[off].sum()
        heat = 0.12 * max(0, 1 - step / (0.8 * steps))
        if gain > 0 or (heat and random.random() < math.exp(gain / heat)):
            on[off], on[i] = False, True
            total += gain
            if total > most:
                most, kept = total, on.copy()
    found = []
    for i in np.nonzero(kept)[0]:
        v, u = vs[i], us[i]
        core = part[max(0, v - round(0.45 * K)):v + round(0.45 * K) + 1, max(0, u - round(1.7 * K)):u + round(1.7 * K) + 1].reshape(-1, 3)
        a, b = u0 + (u + 0.5) / K, v0 + (v + 0.5) / K
        # Dark and greener than it is red: the hedge beside the lot.
        r, g, b_ = np.median(core, 0)
        if g > r + 3 and g < 135:
            continue
        # Bare earth and dry grass beside the kerb. Hardly any car has their colour.
        if 3 < r - g < 30 and g - b_ > 4 and 15 < r - b_ < 55:
            continue
        found.append((ring[0][0] + a * c - b * s, ring[0][1] + a * s + b * c, t, *paint(core)))
    return found


def paint(core):
    """The colour of a car's lacquer from the points over it: what is left without the glass, and without the haze below the aeroplane."""
    light = core.mean(1)
    # Black and blue cars are darker than their windows are, and all others lighter.
    body = core[light >= np.percentile(light, 40)].mean(0) if np.percentile(light, 60) > 125 else core[light <= np.percentile(light, 70)].mean(0)
    # Shade is blue in the photograph, so its black is not the same in each colour, nor is its white.
    clear = (body - np.array([64, 64, 84])) / (np.array([240, 238, 234]) - np.array([64, 64, 84]))
    grey = clear.mean()
    # Hardly coloured is grey, as most cars are. What is coloured was more so before the haze.
    strong = np.clip((np.abs(clear - grey).max() - 0.05) / 0.07, 0, 1)
    return np.clip(grey + (clear - grey) * 1.5 * strong, 0.02, 0.95)


def all_cars(plant, photo):
    """Every car of a plant's lots, none of them over one of another lot."""
    every = []
    for ring, turn, more in LOTS.get(plant, []):
        for car in cars_of(photo, ring, turn, more):
            if all(math.hypot(car[0] - o[0], car[1] - o[1]) > 1.7 for o in every):
                every.append(car)
    return every


def packed(cars):
    """Quarters of a metre, 128ths of half a turn, and four bits of each colour, as `small` of make.py has numbers."""
    out, last = bytearray(), (0, 0)
    signed = lambda n: 2 * n if n >= 0 else -2 * n - 1
    for x, y, t, *rgb in sorted(cars, key=lambda c: (c[1] // 20, c[0] * (-1) ** (c[1] // 20))):
        at = round(x * 4), round(y * 4)
        r, g, b = (min(15, int(v * 16)) for v in rgb)
        for n in (signed(at[0] - last[0]), signed(at[1] - last[1]), round(t / math.pi * 128) % 128, r * 256 + g * 16 + b):
            while n > 127:
                out.append(n & 127 | 128)
                n >>= 7
            out.append(n)
        last = at
    return base64.b64encode(out).decode()


def without(photo, cars, lots):
    """The photograph with ground where the cars stood and where they threw their shadows."""
    n = photo.shape[0]
    q = n / WIDE
    out = photo.copy()
    im = PIL.Image.new("L", (n, n))
    draw = PIL.ImageDraw.Draw(im)
    for x, y, t, *_ in cars:
        c, s = math.cos(t), math.sin(t)
        a, b = LONG / 2 + 0.7, ACROSS / 2 + 0.6
        draw.polygon([((x + u * c - v * s) * q, (WIDE - y - u * s - v * c) * q) for u, v in ((-a, -b), (a, -b), (a, b), (-a, b))], fill=1)
    gone = np.asarray(im) > 0
    for ring, _, more in lots:
        ring = np.array(ring, float)
        (x0, y0), (x1, y1) = ring.min(0) - 14, ring.max(0) + 14
        a0, a1, b0, b1 = (int(np.clip(v, 0, n)) for v in (x0 * q, x1 * q, (WIDE - y1) * q, (WIDE - y0) * q))
        part, hole = out[b0:b1, a0:a1].copy(), gone[b0:b1, a0:a1]
        if not hole.any():
            continue
        if "ground" in more:
            # Where cars stand side by side what shows between them is their shadow, and the lot's own colour is known.
            lot = PIL.Image.new("L", (a1 - a0, b1 - b0))
            PIL.ImageDraw.Draw(lot).polygon([(x * q - a0, (WIDE - y) * q - b0) for x, y in ring], fill=1)
            hole = hole | nd.binary_dilation(np.asarray(lot) > 0, iterations=2)
        open_ = ~hole
        ground, seen = np.zeros_like(part), np.zeros(hole.shape)
        for wide in (1.5, 4, 9, 20):
            weight = nd.gaussian_filter(open_.astype(float), wide)
            spread = np.stack([nd.gaussian_filter(part[..., i] * open_, wide) for i in range(3)], -1)
            take = np.clip(weight / 0.25, 0, 1) * (1 - seen)
            ground += spread / np.maximum(weight, 1e-6)[..., None] * take[..., None]
            seen += take
        ground /= np.maximum(seen, 1e-6)[..., None]
        if "ground" in more:
            inner = nd.gaussian_filter(nd.binary_erosion(hole, iterations=3).astype(float), 2)[..., None]
            ground = ground * (1 - inner) + np.array(more["ground"], float) * inner
        grain = nd.gaussian_filter(np.random.default_rng(5).normal(size=hole.shape), 0.8)
        grain *= 2.2 / grain.std()
        mask = np.clip(nd.gaussian_filter(nd.binary_dilation(hole).astype(float), 0.8), 0, 1)[..., None]
        out[b0:b1, a0:a1] = part * (1 - mask) + (ground + grain[..., None]) * mask
    return out


# How far to each side of its line a street is looked over, m: a freeway's own side, a main road, a ramp, a street and a lane.
BESIDE = [12, 10, 6, 6.5, 4]
# Roads that the city's map leaves out or has as a mere street, by plant: m to each side, and the corners of their middle line.
WAYS = {
    3: [(9, [(884, 620), (921, 698), (960, 785), (993, 870), (1013, 916), (1035, 970), (1090, 1100)]), (9, [(900, 468), (948, 576.7), (978, 650), (1005, 708), (1036.7, 776.7), (1068, 848), (1120, 964), (1190, 1122)])],
    4: [(11, [(616, 420), (610, 460), (604, 540), (592, 604), (578, 680), (580, 820), (581, 924), (570, 988), (548, 1040), (500, 1098), (452, 1136)])],
}


def driven_off(photo, lines):
    """
    The photograph without what was on the move. Each street is laid out straight, and a place that differs from most of
    the street before and behind it, and is as large as a vehicle, gets their colour. Lines along the street stay as they
    are, and so does whatever runs right across it. `lines` has how far to each side of a street to look, and its corners, m from the south-west.
    """
    n, step, out = photo.shape[0], 0.3, photo.copy()
    q = n / WIDE
    total, many = np.zeros_like(photo), np.zeros((n, n), np.float32)
    count = 0
    for beside, line in lines:
        gone = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(line, axis=0).T))])
        if gone[-1] < 12:
            continue
        s = np.arange(0, gone[-1], step)
        x, y = np.interp(s, gone, line[:, 0]), np.interp(s, gone, line[:, 1])
        if not ((x > -20) & (x < WIDE + 20) & (y > -20) & (y < WIDE + 20)).any():
            continue
        # The way it runs, without a jerk at its corners.
        round_ = lambda v: nd.gaussian_filter1d(v, 5 / step, mode="nearest")
        dx, dy = np.gradient(round_(x)), np.gradient(round_(y))
        long = np.maximum(np.hypot(dx, dy), 1e-6)
        across = np.arange(-beside, beside + step / 2, step)
        X, Y = x[:, None] + across * (dy / long)[:, None], y[:, None] - across * (dx / long)[:, None]
        a, b = X * q - 0.5, (WIDE - Y) * q - 0.5
        strip = np.stack([nd.map_coordinates(photo[..., i], [b, a], order=1, mode="nearest") for i in range(3)], -1)
        # Every other metre of it does for the middle one of forty metres.
        few = strip[:: round(1.5 / step)]
        most = np.stack([nd.zoom(nd.median_filter(few[..., i], (min(27, max(3, len(few) | 1)), 1), mode="nearest"), (len(strip) / len(few), 1), order=1, mode="nearest", grid_mode=True) for i in range(3)], -1)[: len(strip)]
        apart = np.abs(strip[: len(most)] - most).max(-1)
        odd = nd.binary_closing(nd.gaussian_filter(apart, 1) > 15, np.ones((5, 3)))
        marks, found = nd.label(odd)
        keep = np.zeros(found + 1, bool)
        for i, where in enumerate(nd.find_objects(marks), 1):
            l, w = ((v.stop - v.start) * step for v in where)
            if 2.4 < l < 24 and 1.1 < w < 5 and (marks[where] == i).sum() * step**2 > 3:
                keep[i] = True
        count += keep.sum()
        hole = nd.binary_dilation(keep[marks], iterations=4)
        i, j = np.nonzero(hole)
        px, py = a[i, j].round().astype(int), b[i, j].round().astype(int)
        ok = (px >= 0) & (px < n) & (py >= 0) & (py < n)
        np.add.at(total, (py[ok], px[ok]), most[i[ok], j[ok]])
        np.add.at(many, (py[ok], px[ok]), 1)
    hole = nd.binary_closing(many > 0, np.ones((3, 3))) & (many > 0)
    grain = nd.gaussian_filter(np.random.default_rng(7).normal(size=(n, n)), 0.7)
    grain *= 2 / grain.std()
    fill = total / np.maximum(many, 1)[..., None] + grain[..., None]
    mask = np.clip(nd.gaussian_filter(hole.astype(np.float32), 0.7) * 1.6, 0, 1) * hole
    print(count, "vehicles on the move")
    return out * (1 - mask[..., None]) + fill * mask[..., None]


def outlines(text):
    """The buildings of a plant's file, each as a polygon, m from the south-west corner."""
    out = []
    for kind, numbers, spots in tops.read(text):
        ring = [(x / 4, y / 4) for x, y in spots]
        if kind == tops.BOX:
            continue
        if kind % 16:
            w, d, turn = numbers[0] / 4, numbers[1] / 4, numbers[2] / 256 * math.pi
            c, s = math.cos(turn), math.sin(turn)
            ring = [(ring[0][0] + u * c - v * s, ring[0][1] + u * s + v * c) for u, v in ((-w / 2, -d / 2), (w / 2, -d / 2), (w / 2, d / 2), (-w / 2, d / 2))]
        if len(ring) > 2:
            out.append(shapely.Polygon(ring).buffer(0))
    return out


def clear_of_walls(cars, buildings):
    """
    The cars with none of them in a wall. In the photograph a roof leans away from the aeroplane by up to a fifth of its
    height, so that a car before a wall can seem to stand a little inside it. Such a car is moved out. One that would have to
    go further than its own half length was never a car, and neither was one that would then stand in another.
    """
    tree, out, moved = shapely.STRtree(buildings), [], []
    for x, y, t, *rgb in cars:
        c, s = math.cos(t), math.sin(t)
        body = shapely.Polygon([(x + u * c - v * s, y + u * s + v * c) for u, v in ((-2.45, -1), (2.45, -1), (2.45, 1), (-2.45, 1))])
        hit = [buildings[i] for i in tree.query(body, "intersects") if buildings[i].intersection(body).area > 0.05]
        if hit:
            walls = shapely.union_all(hit)
            moves = ((far, a) for far in np.arange(0.2, 2.41, 0.2) for a in np.arange(0, 2 * math.pi, math.pi / 12))
            to = next(((far * math.cos(a), far * math.sin(a)) for far, a in moves if walls.intersection(shapely.affinity.translate(body, far * math.cos(a), far * math.sin(a))).area < 0.05), None)
            if not to:
                continue
            moved.append(((x + to[0], y + to[1], t, *rgb), shapely.affinity.translate(body, *to)))
        else:
            out.append(((x, y, t, *rgb), body))
    # Those that stay where they were seen come first.
    stand = []
    for car, body in out + moved:
        if all(math.dist(car[:2], other[:2]) > 5 or body.intersection(b).area < 0.5 for other, b in stand):
            stand.append((car, body))
    return [car for car, _ in stand]


def add(plant, picture, streets, look=None):
    """Writes the cars of one plant into its file, and its photograph without them. `streets` has each street's kind and its corners, m from the south-west."""
    photo = np.asarray(picture.convert("RGB"), np.float32)
    cars = all_cars(plant, photo)
    path = HERE / f"round-{plant}.json"
    record = json.loads(path.read_text())
    stand = clear_of_walls(cars, outlines(record["buildings"]))
    record["cars"] = packed(stand)
    path.write_text(json.dumps(record, separators=(",", ":"), ensure_ascii=False) + "\n")
    lines = [(BESIDE[kind], line) for kind, line in streets] + [(w, np.array(line, float)) for w, line in WAYS.get(plant, [])]
    clear = driven_off(without(photo, cars, LOTS.get(plant, [])), lines)
    clear, _ = shades.lit(plant, clear, record)
    clear = emptied(plant, PIL.Image.fromarray(clear.clip(0, 255).astype(np.uint8)))
    clear.save(HERE / f"../media/air/san-antonio-{plant}.webp", quality=55, method=6)
    print(f"round-{plant}.json: {len(stand)} cars ({sum(a not in cars for a in stand)} moved away from a wall, {len(cars) - len(stand)} left out), {len(record['cars']) / 1000:.1f} kB more")
    if look:
        draw, k = PIL.ImageDraw.Draw(clear), clear.width / WIDE
        for x, y, t, *rgb in stand:
            c, s = math.cos(t), math.sin(t)
            corners = [((x + u * c - v * s) * k, (WIDE - y - u * s - v * c) * k) for u, v in ((-2.35, -0.92), (2.35, -0.92), (2.35, 0.92), (-2.35, 0.92))]
            draw.polygon(corners, fill=tuple(int(255 * v) for v in rgb), outline="#000")
        clear.save(pathlib.Path(look) / f"parked-{plant}.png")
