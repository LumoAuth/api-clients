# AdminMcpServersUserGrantsListResponseDataItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**UserId** | Pointer to **string** |  | [optional] 
**AllTools** | Pointer to **bool** | The user may call every tool of the server. | [optional] 
**Tools** | Pointer to **[]string** | Tools granted one by one. | [optional] 

## Methods

### NewAdminMcpServersUserGrantsListResponseDataItem

`func NewAdminMcpServersUserGrantsListResponseDataItem() *AdminMcpServersUserGrantsListResponseDataItem`

NewAdminMcpServersUserGrantsListResponseDataItem instantiates a new AdminMcpServersUserGrantsListResponseDataItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminMcpServersUserGrantsListResponseDataItemWithDefaults

`func NewAdminMcpServersUserGrantsListResponseDataItemWithDefaults() *AdminMcpServersUserGrantsListResponseDataItem`

NewAdminMcpServersUserGrantsListResponseDataItemWithDefaults instantiates a new AdminMcpServersUserGrantsListResponseDataItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetUserId

`func (o *AdminMcpServersUserGrantsListResponseDataItem) GetUserId() string`

GetUserId returns the UserId field if non-nil, zero value otherwise.

### GetUserIdOk

`func (o *AdminMcpServersUserGrantsListResponseDataItem) GetUserIdOk() (*string, bool)`

GetUserIdOk returns a tuple with the UserId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUserId

`func (o *AdminMcpServersUserGrantsListResponseDataItem) SetUserId(v string)`

SetUserId sets UserId field to given value.

### HasUserId

`func (o *AdminMcpServersUserGrantsListResponseDataItem) HasUserId() bool`

HasUserId returns a boolean if a field has been set.

### GetAllTools

`func (o *AdminMcpServersUserGrantsListResponseDataItem) GetAllTools() bool`

GetAllTools returns the AllTools field if non-nil, zero value otherwise.

### GetAllToolsOk

`func (o *AdminMcpServersUserGrantsListResponseDataItem) GetAllToolsOk() (*bool, bool)`

GetAllToolsOk returns a tuple with the AllTools field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllTools

`func (o *AdminMcpServersUserGrantsListResponseDataItem) SetAllTools(v bool)`

SetAllTools sets AllTools field to given value.

### HasAllTools

`func (o *AdminMcpServersUserGrantsListResponseDataItem) HasAllTools() bool`

HasAllTools returns a boolean if a field has been set.

### GetTools

`func (o *AdminMcpServersUserGrantsListResponseDataItem) GetTools() []string`

GetTools returns the Tools field if non-nil, zero value otherwise.

### GetToolsOk

`func (o *AdminMcpServersUserGrantsListResponseDataItem) GetToolsOk() (*[]string, bool)`

GetToolsOk returns a tuple with the Tools field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTools

`func (o *AdminMcpServersUserGrantsListResponseDataItem) SetTools(v []string)`

SetTools sets Tools field to given value.

### HasTools

`func (o *AdminMcpServersUserGrantsListResponseDataItem) HasTools() bool`

HasTools returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


