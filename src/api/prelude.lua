local function merge(a, b)
    local r = {}
    for k, v in pairs(a) do r[k] = v end
    for k, v in pairs(b) do
        r[k] = (type(v) == "table" and type(r[k]) == "table") and merge(r[k], v) or v
    end
    return r
end
return merge
