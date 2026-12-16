# AdminMcpServersUserGrantsListResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to [**[]AdminMcpServersUserGrantsListResponseDataItem**](AdminMcpServersUserGrantsListResponseDataItem.md) |  | [optional] 
**ServerId** | Pointer to **string** |  | [optional] 

## Methods

### NewAdminMcpServersUserGrantsListResponse

`func NewAdminMcpServersUserGrantsListResponse() *AdminMcpServersUserGrantsListResponse`

NewAdminMcpServersUserGrantsListResponse instantiates a new AdminMcpServersUserGrantsListResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminMcpServersUserGrantsListResponseWithDefaults

`func NewAdminMcpServersUserGrantsListResponseWithDefaults() *AdminMcpServersUserGrantsListResponse`

NewAdminMcpServersUserGrantsListResponseWithDefaults instantiates a new AdminMcpServersUserGrantsListResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *AdminMcpServersUserGrantsListResponse) GetData() []AdminMcpServersUserGrantsListResponseDataItem`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *AdminMcpServersUserGrantsListResponse) GetDataOk() (*[]AdminMcpServersUserGrantsListResponseDataItem, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *AdminMcpServersUserGrantsListResponse) SetData(v []AdminMcpServersUserGrantsListResponseDataItem)`

SetData sets Data field to given value.

### HasData

`func (o *AdminMcpServersUserGrantsListResponse) HasData() bool`

HasData returns a boolean if a field has been set.

### GetServerId

`func (o *AdminMcpServersUserGrantsListResponse) GetServerId() string`

GetServerId returns the ServerId field if non-nil, zero value otherwise.

### GetServerIdOk

`func (o *AdminMcpServersUserGrantsListResponse) GetServerIdOk() (*string, bool)`

GetServerIdOk returns a tuple with the ServerId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetServerId

`func (o *AdminMcpServersUserGrantsListResponse) SetServerId(v string)`

SetServerId sets ServerId field to given value.

### HasServerId

`func (o *AdminMcpServersUserGrantsListResponse) HasServerId() bool`

HasServerId returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


