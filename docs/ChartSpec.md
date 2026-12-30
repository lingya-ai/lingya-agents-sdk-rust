# ChartSpec

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**version** | **i32** | 字段 version / version field。 |
**r#type** | **Type** | 类型判别值 / type discriminator。 (enum: BAR, LINE, BAR_LINE, STACKED_BAR, PIE, AREA, FUNNEL, RADAR, SCATTER, HEATMAP, BOXPLOT, SANKEY) |
**title** | **String** | 标题 / title。 |
**subtitle** | Option<**String**> | 字段 subtitle / subtitle field。 | [optional]
**category_column** | Option<**String**> | 类目轴列名；无类目轴的 V2 图表（如散点图、桑基图、热力图）可省略或为 null。 / Category axis column name; omitted or null for V2 charts without a category axis (such as scatter, Sankey, or heatmap). | [optional]
**category_type** | Option<**CategoryType**> | 类目轴类型（CATEGORY / TIME）；无类目轴的 V2 图表可省略或为 null。 / Category axis type (CATEGORY / TIME); omitted or null for V2 charts without a category axis. (enum: CATEGORY, TIME) | [optional]
**orientation** | **Orientation** | 字段 orientation / orientation field。 (enum: VERTICAL, HORIZONTAL) |
**series** | [**Vec<models::ChartSeries>**](ChartSeries.md) | 字段 series / series field。 |
**legend** | **bool** | 字段 legend / legend field。 |
**data_zoom** | **DataZoom** | 字段 dataZoom / data zoom field。 (enum: NONE, AUTO) |
**null_policy** | **NullPolicy** | 字段 nullPolicy / null policy field。 (enum: GAP, ZERO, REJECT) |
**x_column** | Option<**String**> | 散点图或二维图表 X 轴列名（V2）。 / X-axis column name for scatter or 2D charts (V2). | [optional]
**x_axis_type** | Option<**XAxisType**> | 散点图 X 轴语义类型（VALUE / TIME，V2）。 / Semantic X-axis type for scatter charts (VALUE / TIME, V2). (enum: VALUE, TIME) | [optional]
**x_number_format** | Option<[**models::ChartNumberFormat**](ChartNumberFormat.md)> | 散点图数值 X 轴格式化配置（V2）。 / Number formatting configuration for numeric X-axis in scatter charts (V2). | [optional]
**y_column** | Option<**String**> | 二维图表（如热力图）Y 轴列名（V2）。 / Y-axis column name for 2D charts such as heatmaps (V2). | [optional]
**group_column** | Option<**String**> | 分组列名（如散点图系列分组，V2）。 / Grouping column name (such as series grouping in scatter charts, V2). | [optional]
**size_column** | Option<**String**> | 气泡图点大小绑定列名（V2）。 / Column name controlling point size in bubble/scatter charts (V2). | [optional]
**label_column** | Option<**String**> | 数据点标签列名（V2）。 / Column name providing point labels (V2). | [optional]
**boxplot_mode** | Option<**BoxplotMode**> | 箱线图数据输入模式（RAW 原始明细 / PRECOMPUTED 预聚合五数，V2）。 / Boxplot data input mode (RAW detail rows or PRECOMPUTED five-number summary, V2). (enum: RAW, PRECOMPUTED) | [optional]
**boxplot_columns** | Option<[**models::ChartBoxplotColumns**](ChartBoxplotColumns.md)> | 预聚合箱线图五数概括列绑定（V2）。 / Column bindings for precomputed boxplot five-number summaries (V2). | [optional]
**source_column** | Option<**String**> | 桑基图起点节点列名（V2）。 / Source node column name for Sankey diagrams (V2). | [optional]
**target_column** | Option<**String**> | 桑基图终点节点列名（V2）。 / Target node column name for Sankey diagrams (V2). | [optional]
**funnel_sort** | Option<**FunnelSort**> | 漏斗图阶段排序方式（NONE 保持查询顺序 / DESCENDING 降序，V2）。 / Stage sorting mode for funnel charts (NONE to preserve query order, or DESCENDING, V2). (enum: NONE, DESCENDING) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


