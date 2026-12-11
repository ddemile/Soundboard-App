import { useVirtualizer } from "@tanstack/react-virtual";
import { ChangeEvent, useMemo, useRef, useState } from "react";
import * as bsIcons from "react-icons/bs";
import { Card } from "./ui/card.tsx";
import { Input } from "./ui/input.tsx";

const COLUMNS = 8
const ROW_WIDTH = 350

export default function IconSelector({ onIconClick }: { onIconClick?: ({ name }: { name: string }) => void }) {
    const rowSize = useRef(8)
    const [value, setValue] = useState("")
    const [icons] = useState(Object.entries(bsIcons))
    const filteredIcons = useMemo(() => icons.filter(([name]) => {
        if (value === '') return true;

        return name.toLowerCase().includes(value.toLowerCase())
    }), [value])

    const parentRef = useRef(null)

    const handleChange = (e: ChangeEvent<HTMLInputElement>) => {
        const { value } = e.target;

        setValue(value)
    }

    const rowVirtualizer = useVirtualizer({
        count: Math.ceil(filteredIcons.length / rowSize.current),
        getScrollElement: () => parentRef.current,
        estimateSize: () => ROW_WIDTH / COLUMNS,
    })

    return (
        <Card className="bg-stone-950/90 IconSelector p-0">
            <div
                ref={parentRef}
                style={{
                    height: '300px',
                    width: `${ROW_WIDTH}px`,
                    overflow: 'auto', // Make it scroll!
                }}
                className="p-4"
            >
                <Input value={value} onChange={handleChange} placeholder="Search an icon" className="w-full sticky top-0 mb-2 bg-stone-900/90! z-10" />

                {/* The large inner element to hold all of the items */}
                <div
                    style={{
                        height: `${rowVirtualizer.getTotalSize()}px`,
                        width: '100%',
                        position: 'relative',
                    }}
                >
                {/* Only the visible items in the virtualizer, manually positioned to be in view */}
                {rowVirtualizer.getVirtualItems().map((virtualItem) => {
                    const icons = filteredIcons.slice(virtualItem.index * rowSize.current, virtualItem.index * rowSize.current + rowSize.current)

                    return (
                        <div
                            key={virtualItem.key}
                            style={{
                                position: 'absolute',
                                top: 0,
                                left: 0,
                                width: '100%',
                                height: `${virtualItem.size}px`,
                                transform: `translateY(${virtualItem.start}px)`,
                                gridTemplateColumns: `repeat(${COLUMNS}, minmax(0, 1fr))`,
                            }}
                            className="grid"
                            >
                            {icons.map(([name, Icon]) => (
                                <div key={name} onClick={() => onIconClick?.({ name })} className="flex items-center justify-center rounded hover:bg-stone-800 cursor-pointer transition-colors">
                                    <Icon className="hover:cursor-pointer" size={"80%"} />
                                </div>
                            ))}
                        </div>
                    )
                })}
                </div>
            </div>
        </Card>
    )

    // return (
    //     <div className="border-[1px] border-zinc-300 dark:border-zinc-800 rounded flex w-96 h-auto min-h-[322px] overflow-hidden flex-col bg-neutral-200 dark:bg-zinc-900">
    //         <input placeholder="Type something..." className="rounded p-0.5 m-1 outline-hidden" value={value} onChange={handleChange}></input>
    //         <AutoSizer>
    //             {({ width, height }) => {
    //                 const rowCount = 12

    //                 return <Grid autoContainerWidth className="list-none" columnWidth={32} columnCount={rowCount} rowCount={Math.ceil(filteredIcons.length / rowCount)} width={width} height={height} rowHeight={32} cellRenderer={({ columnIndex, rowIndex, style }) => {
    //                     const item = filteredIcons[columnIndex + rowIndex * rowCount]

    //                     if (!item || !item[1]) return <div> </div>

    //                     const Icon = item[1]

    //                     return <li title={item[0]} style={style} className="p-1 cursor-pointer" key={item[0]} onClick={() => onIconClick?.({ name: item[0] })}>
    //                         <Icon size={"auto"} />
    //                     </li>
    //                 }}>
    //                 </Grid>
    //             }
    //             }
    //         </AutoSizer>
    //     </div>
    // )
}
