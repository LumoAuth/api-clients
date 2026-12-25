# McpServerRuntimeToolsResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Mode** | Pointer to **string** |  | [optional] 
**BaselineCreated** | Pointer to **bool** |  | [optional] 
**Tools** | Pointer to [**[]McpServerRuntimeToolsResponseToolsItem**](McpServerRuntimeToolsResponseToolsItem.md) |  | [optional] 
**Rejected** | Pointer to **[]map[string]interface{}** |  | [optional] 
**ReviewUrl** | Pointer to **string** |  | [optional] 

## Methods

### NewMcpServerRuntimeToolsResponse

`func NewMcpServerRuntimeToolsResponse() *McpServerRuntimeToolsResponse`

NewMcpServerRuntimeToolsResponse instantiates a new McpServerRuntimeToolsResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewMcpServerRuntimeToolsResponseWithDefaults

`func NewMcpServerRuntimeToolsResponseWithDefaults() *McpServerRuntimeToolsResponse`

NewMcpServerRuntimeToolsResponseWithDefaults instantiates a new McpServerRuntimeToolsResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetMode

`func (o *McpServerRuntimeToolsResponse) GetMode() string`

GetMode returns the Mode field if non-nil, zero value otherwise.

### GetModeOk

`func (o *McpServerRuntimeToolsResponse) GetModeOk() (*string, bool)`

GetModeOk returns a tuple with the Mode field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMode

`func (o *McpServerRuntimeToolsResponse) SetMode(v string)`

SetMode sets Mode field to given value.

### HasMode

`func (o *McpServerRuntimeToolsResponse) HasMode() bool`

HasMode returns a boolean if a field has been set.

### GetBaselineCreated

`func (o *McpServerRuntimeToolsResponse) GetBaselineCreated() bool`

GetBaselineCreated returns the BaselineCreated field if non-nil, zero value otherwise.

### GetBaselineCreatedOk

`func (o *McpServerRuntimeToolsResponse) GetBaselineCreatedOk() (*bool, bool)`

GetBaselineCreatedOk returns a tuple with the BaselineCreated field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetBaselineCreated

`func (o *McpServerRuntimeToolsResponse) SetBaselineCreated(v bool)`

SetBaselineCreated sets BaselineCreated field to given value.

### HasBaselineCreated

`func (o *McpServerRuntimeToolsResponse) HasBaselineCreated() bool`

HasBaselineCreated returns a boolean if a field has been set.

### GetTools

`func (o *McpServerRuntimeToolsResponse) GetTools() []McpServerRuntimeToolsResponseToolsItem`

GetTools returns the Tools field if non-nil, zero value otherwise.

### GetToolsOk

`func (o *McpServerRuntimeToolsResponse) GetToolsOk() (*[]McpServerRuntimeToolsResponseToolsItem, bool)`

GetToolsOk returns a tuple with the Tools field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTools

`func (o *McpServerRuntimeToolsResponse) SetTools(v []McpServerRuntimeToolsResponseToolsItem)`

SetTools sets Tools field to given value.

### HasTools

`func (o *McpServerRuntimeToolsResponse) HasTools() bool`

HasTools returns a boolean if a field has been set.

### GetRejected

`func (o *McpServerRuntimeToolsResponse) GetRejected() []map[string]interface{}`

GetRejected returns the Rejected field if non-nil, zero value otherwise.

### GetRejectedOk

`func (o *McpServerRuntimeToolsResponse) GetRejectedOk() (*[]map[string]interface{}, bool)`

GetRejectedOk returns a tuple with the Rejected field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRejected

`func (o *McpServerRuntimeToolsResponse) SetRejected(v []map[string]interface{})`

SetRejected sets Rejected field to given value.

### HasRejected

`func (o *McpServerRuntimeToolsResponse) HasRejected() bool`

HasRejected returns a boolean if a field has been set.

### GetReviewUrl

`func (o *McpServerRuntimeToolsResponse) GetReviewUrl() string`

GetReviewUrl returns the ReviewUrl field if non-nil, zero value otherwise.

### GetReviewUrlOk

`func (o *McpServerRuntimeToolsResponse) GetReviewUrlOk() (*string, bool)`

GetReviewUrlOk returns a tuple with the ReviewUrl field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetReviewUrl

`func (o *McpServerRuntimeToolsResponse) SetReviewUrl(v string)`

SetReviewUrl sets ReviewUrl field to given value.

### HasReviewUrl

`func (o *McpServerRuntimeToolsResponse) HasReviewUrl() bool`

HasReviewUrl returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


