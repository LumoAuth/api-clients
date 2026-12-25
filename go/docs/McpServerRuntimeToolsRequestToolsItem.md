# McpServerRuntimeToolsRequestToolsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Definition** | **map[string]interface{}** | The tool as a tools/list result carries it: name, title, description, inputSchema, outputSchema, annotations. | 
**Hash** | Pointer to **string** | The hash that the server computed (sha256:…). LumoAuth computes its own. | [optional] 

## Methods

### NewMcpServerRuntimeToolsRequestToolsItem

`func NewMcpServerRuntimeToolsRequestToolsItem(definition map[string]interface{}, ) *McpServerRuntimeToolsRequestToolsItem`

NewMcpServerRuntimeToolsRequestToolsItem instantiates a new McpServerRuntimeToolsRequestToolsItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewMcpServerRuntimeToolsRequestToolsItemWithDefaults

`func NewMcpServerRuntimeToolsRequestToolsItemWithDefaults() *McpServerRuntimeToolsRequestToolsItem`

NewMcpServerRuntimeToolsRequestToolsItemWithDefaults instantiates a new McpServerRuntimeToolsRequestToolsItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetDefinition

`func (o *McpServerRuntimeToolsRequestToolsItem) GetDefinition() map[string]interface{}`

GetDefinition returns the Definition field if non-nil, zero value otherwise.

### GetDefinitionOk

`func (o *McpServerRuntimeToolsRequestToolsItem) GetDefinitionOk() (*map[string]interface{}, bool)`

GetDefinitionOk returns a tuple with the Definition field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDefinition

`func (o *McpServerRuntimeToolsRequestToolsItem) SetDefinition(v map[string]interface{})`

SetDefinition sets Definition field to given value.


### GetHash

`func (o *McpServerRuntimeToolsRequestToolsItem) GetHash() string`

GetHash returns the Hash field if non-nil, zero value otherwise.

### GetHashOk

`func (o *McpServerRuntimeToolsRequestToolsItem) GetHashOk() (*string, bool)`

GetHashOk returns a tuple with the Hash field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetHash

`func (o *McpServerRuntimeToolsRequestToolsItem) SetHash(v string)`

SetHash sets Hash field to given value.

### HasHash

`func (o *McpServerRuntimeToolsRequestToolsItem) HasHash() bool`

HasHash returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


